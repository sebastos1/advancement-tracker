use notify::{EventKind, RecursiveMode};
use regex::Regex;
use notify::Watcher;
use active_win_pos_rs::get_active_window;
use sysinfo::{System, ProcessesToUpdate};
use tauri::{async_runtime::JoinHandle, Manager};
use std::{collections::HashMap, fs, path::Path, time::Duration};
use crate::load::{update_instance, update_world};

pub fn start_window_watcher(app: tauri::AppHandle) -> JoinHandle<()> {
    tauri::async_runtime::spawn(async move {
        let mut system = System::new();
        
        loop {
            match get_active_window() {
                Ok(active_window) if active_window.title.starts_with("Minecraft") => {
                    system.refresh_processes(ProcessesToUpdate::All, true);

                    #[cfg(target_os = "windows")]
                    let cmd_args = use_wmi().await.unwrap_or_default();
                    
                    #[cfg(not(target_os = "windows"))]
                    let cmd_args = {
                        if let Some(process) = system.process(sysinfo::Pid::from_u32(active_window.process_id as u32)) {
                            process.cmd().join(" ")
                        } else {
                            String::new()
                        }
                    };

                    if let (Some(minecraft_path), Some(jar_path)) = 
                        (parse_minecraft_path(&cmd_args), parse_jar_path(&cmd_args)) {
                        
                        let instance_changed = {
                            let state = app.state::<crate::State>();
                            let app_state = state.read().await;
                            
                            let jar_changed = app_state.settings.jar_path.as_ref().map(|p| p.to_string_lossy().to_string()) != Some(jar_path.clone());
                            let instance_changed = app_state.settings.instance_path.as_ref().map(|p| p.to_string_lossy().to_string()) != Some(minecraft_path.clone());
                            jar_changed || instance_changed
                        };
                        
                        if instance_changed {
                            println!("Instance changed");
                            update_instance(&app, &jar_path, &minecraft_path).await;

                            // stop old world watcher
                            {
                                let state = app.state::<crate::State>();
                                let mut app_state = state.write().await;
                                if let Some(handle) = app_state.world_watcher.take() {
                                    handle.abort();
                                }
                            }

                            let saves_path = std::path::PathBuf::from(&minecraft_path).join("saves");
                            if let Ok(handle) = start_world_watcher(app.clone(), saves_path).await {
                                let state = app.state::<crate::State>();
                                let mut app_state = state.write().await;
                                app_state.world_watcher = Some(handle);
                            }
                        }
                    }
                }
                _ => {}
            }
            
            tokio::time::sleep(tokio::time::Duration::from_secs(10)).await;
        }
    })
}

pub async fn start_world_watcher(app: tauri::AppHandle, saves_path: std::path::PathBuf) -> anyhow::Result<JoinHandle<()>> {
    let handle = tauri::async_runtime::spawn(async move {
        while !saves_path.exists() {
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        
        let mut last_events: HashMap<std::path::PathBuf, std::time::SystemTime> = HashMap::new();
        
        let saves_path2 = saves_path.clone();
        let app_clone = app.clone();
        let mut watcher = notify::recommended_watcher(move |res: Result<notify::Event, notify::Error>| {
            if let Ok(event) = res {
                if matches!(event.kind, EventKind::Create(_) | EventKind::Modify(_) | EventKind::Access(_)) {
                    let now = std::time::SystemTime::now();
                    
                    let should_process = event.paths.iter().any(|path| {
                        if let Some(&last_time) = last_events.get(path) {
                            now.duration_since(last_time).unwrap_or(Duration::ZERO) > Duration::from_millis(500)
                        } else {
                            true
                        }
                    });
                    
                    if !should_process {
                        return;
                    }
                    
                    for path in &event.paths {
                        last_events.insert(path.clone(), now);
                    }
                    
                    let saves_str = saves_path2.to_string_lossy().to_string();
                    
                    tauri::async_runtime::spawn({
                        let app_clone = app_clone.clone();
                        async move {
                            tokio::time::sleep(Duration::from_millis(200)).await;
                            if let Some(world_name) = get_latest_world(&saves_str) {
                                let new_world_path = std::path::PathBuf::from(&saves_str).join(&world_name);
                                
                                let should_update = {
                                    let state = app_clone.state::<crate::State>();
                                    let app_state = state.read().await;
                                    app_state.settings.world_path.as_ref() != Some(&new_world_path)
                                };
                                
                                if should_update {
                                    println!("[WORLD] World changed to: {}", world_name);
                                    update_world(&app_clone, &new_world_path.to_string_lossy()).await;
                                }
                            }
                        }
                    });
                }
            }
        }).unwrap();
        
        watcher.watch(&saves_path, RecursiveMode::NonRecursive).unwrap();

        // get initial last world
        if let Some(world_name) = get_latest_world(&saves_path.to_string_lossy()) {
            let new_world_path = saves_path.join(&world_name);
            
            let should_update = {
                let state = app.state::<crate::State>();
                let app_state = state.read().await;
                app_state.settings.world_path.as_ref() != Some(&new_world_path)
            };
            
            if should_update {
                println!("[WORLD] Initial world set to: {}", world_name);
                update_world(&app, &new_world_path.to_string_lossy()).await;
            }
        }

        std::future::pending::<()>().await;
    });
    
    Ok(handle)
}

fn parse_jar_path(args: &str) -> Option<String> {
    if let Some(cp_start) = args.find("-cp ") {
        let cp_part = &args[cp_start + 4..];
        let cp_end = cp_part.find(" -").unwrap_or(cp_part.len());
        let classpath = &cp_part[..cp_end];
        // println!("{:?}", classpath);

        let separator = if cfg!(windows) { ';' } else { ':' };
        
        // the .jar is always in versions/<version>/<version>.jar
        for jar_path in classpath.split(separator) {
            if jar_path.ends_with(".jar") && jar_path.contains("versions") && !jar_path.contains("libraries") {
                return Some(jar_path.to_string());
            }
        }
    }
    
    None
}

fn parse_minecraft_path(args: &str) -> Option<String> {
    // --gameDir flag
    if let Some(start) = args.find("--gameDir ") {
        let after_flag = &args[start + "--gameDir ".len()..];
        
        if after_flag.starts_with('"') {
            let end = after_flag[1..].find('"')? + 1;
            return Some(after_flag[1..end].to_string());
        } else {
            let end = after_flag.find(" --").unwrap_or(after_flag.len());
            return Some(after_flag[..end].trim().to_string());
        }
    }
    
    // Parse from natives path
    if args.contains("-Djava.library.path=") {
        let re = Regex::new(r#"-Djava\.library\.path=([^\s]+)"#).ok()?;
        if let Some(captures) = re.captures(args) {
            let natives_path = captures.get(1)?.as_str();
            
            if natives_path.len() > 8 {
                let base_path = &natives_path[..natives_path.len() - 8];
                let minecraft_path = format!("{}/.minecraft", base_path);
                
                if Path::new(&minecraft_path).exists() {
                    return Some(minecraft_path);
                }
            }
        }
    }
    
    None
}

fn get_latest_world(saves_path: &str) -> Option<String> {
    let saves_dir = fs::read_dir(saves_path).ok()?;
    
    let mut most_recent_path = None;
    let mut latest_time = std::time::SystemTime::UNIX_EPOCH;
    
    for entry in saves_dir.flatten() {
        if entry.file_type().ok()?.is_dir() {
            if let Ok(metadata) = entry.metadata() {
                if let Ok(modified) = metadata.modified() {
                    if modified > latest_time {
                        latest_time = modified;
                        most_recent_path = Some(entry.file_name().to_string_lossy().to_string());
                    }
                }
            }
        }
    }
    
    most_recent_path
}

#[cfg(target_os="windows")]
async fn use_wmi() -> Option<String> {
    use wmi::*;
    let com_con = COMLibrary::new().ok()?;
    let wmi_con = WMIConnection::new(com_con.into()).ok()?;

    let results: Vec<HashMap<String, Variant>> = wmi_con
        .raw_query("SELECT ProcessId, CommandLine FROM Win32_Process WHERE Name = 'javaw.exe'")
        .ok()?;

    for result in results {
        if let Some(Variant::String(cmd_line)) = result.get("CommandLine") {
            if cmd_line.contains("--gameDir") || cmd_line.contains("minecraft") {
                return Some(cmd_line.clone());
            }
        }
    }
    None
}