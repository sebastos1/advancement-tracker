// #![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod load;
mod assets;
mod window;
mod server;
mod watcher;
mod settings;

use std::sync::Arc;
use anyhow::Result;
use serde::Serialize;
use tauri::{Manager, WindowEvent};
use tokio::sync::RwLock;
use tauri::async_runtime::JoinHandle;
use crate::load::{update_instance, update_world};
use crate::{load::{AdvancementManager, AdvancementData, WorldData}, settings::AppSettings};

#[derive(Debug)]
pub struct AppState {
    settings: AppSettings,
    advancement_manager: AdvancementManager,
    advancement_data: Option<AdvancementData>,
    world_data: Option<WorldData>,
    data_versions: DataVersions,
    world_watcher: Option<JoinHandle<()>>, // watches world
    watcher: Option<JoinHandle<()>>, // watches IN the world
    server_handle: Option<JoinHandle<()>>,
}
pub type State = Arc<RwLock<AppState>>;

#[derive(Debug, Serialize, Clone)]
pub struct DataVersions {
    pub advancement: Option<String>,
    pub world: Option<String>,
}

#[tauri::command]
async fn get_data_versions(app: tauri::AppHandle) -> Result<DataVersions, String> {
    let state = app.state::<State>();
    let app_state = state.read().await;
    Ok(app_state.data_versions.clone())
}

#[tauri::command]
async fn get_advancement_data(app: tauri::AppHandle) -> Result<AdvancementData, String> {
    let state = app.state::<State>();
    let app_state = state.read().await;

    println!("get_advancement_data called, advancement_data present: {}", app_state.advancement_data.is_some());

    let Some(ref advancement_data) = app_state.advancement_data else {
        println!("No static data available");
        return Err("No static data loaded yet".to_string());
    };
    
    println!("Returning static data with {} advancements", advancement_data.advancements.len());
    Ok(advancement_data.clone())
}

#[tauri::command]
async fn get_world_data(app: tauri::AppHandle) -> Result<WorldData, String> {
    let state = app.state::<State>();
    let app_state = state.read().await;

    println!("get_world_data called, world_data present: {}", app_state.world_data.is_some());

    let Some(ref world_data) = app_state.world_data else {
        println!("No world data available");
        return Err("No world data loaded yet".to_string());
    };
    
    println!("Returning world data");
    Ok(world_data.clone())
}

#[tauri::command]
async fn start_loading(app: tauri::AppHandle) {
    let app1 = app.clone();
    
    tokio::spawn(async move {
        load_saved_settings(&app1).await;
    });
}

#[tauri::command]
async fn get_data(
    app: tauri::AppHandle, adv_hash: Option<String>, world_hash: Option<String>
) -> Result<(Option<AdvancementData>, Option<WorldData>, DataVersions), String> {
    let needs_reload = {
        let state = app.state::<State>();
        let app_state = state.read().await;
        app_state.data_versions.advancement.is_none() || app_state.data_versions.world.is_none()
    };

    if needs_reload {
        load_saved_settings(&app).await;
    }

    let state = app.state::<State>();
    let app_state = state.read().await;

    println!("Received {:?}, and {:?}", adv_hash, world_hash);
    println!("Had {:?}, and {:?}", app_state.data_versions.advancement, app_state.data_versions.world);

    let advancement_data = if adv_hash != app_state.data_versions.advancement {
        app_state.advancement_data.clone()
    } else { None };
    
    let world_data = if world_hash != app_state.data_versions.world {
        app_state.world_data.clone()
    } else { None };
    
    Ok((advancement_data, world_data, app_state.data_versions.clone()))
}

use std::thread;
use std::time::{Duration, Instant};

fn main() {

    thread::spawn(|| {
        loop {
            let start = Instant::now();
            thread::sleep(Duration::from_millis(100));
            let actual = start.elapsed();
            
            if actual > Duration::from_millis(150) {
                println!("Main thread blocked for {:?}", actual);
            }
        }
    });

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            start_loading,
            get_data,
            get_data_versions,
            get_advancement_data,
            get_world_data,
            crate::assets::get_player_data,
        ])
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { .. } = event {
                if window.label() == "main" {
                    // save window position before it closes
                    if let (Ok(position), Ok(size)) = (window.outer_position(), window.outer_size()) {
                        let window_pos = crate::settings::WindowPos {
                            x: position.x,
                            y: position.y,
                            width: size.width,
                            height: size.height,
                        };
                        
                        let app_handle = window.app_handle().clone();
                        tauri::async_runtime::spawn(async move {
                            let state = app_handle.state::<State>();
                            let mut app_state = state.write().await;
                            app_state.settings.window = Some(window_pos);
                            let _ = app_state.settings.save(&app_handle);
                        });
                    }
                    
                    // close all windows
                    let windows = window.app_handle().webview_windows();
                    for (_label, child_window) in windows {
                        let _ = child_window.close();
                    }
                }
            }
        })
        .setup(|app| {
            let app_handle = app.handle();
            let settings = AppSettings::load(app_handle);

            if let Some(pos) = &settings.window {
                if let Some(main_window) = app.get_webview_window("main") {
                    println!("Restoring window position: {:?}", pos);
                    
                    use tauri::{LogicalPosition, LogicalSize};
                    let _ = main_window.set_position(LogicalPosition::new(pos.x, pos.y));
                    let _ = main_window.set_size(LogicalSize::new(pos.width, pos.height));
                }
            }

            println!("Loaded settings:");
            println!("  jar={:?}", settings.jar_path);
            println!("  instance={:?}", settings.instance_path);
            println!("  world={:?}", settings.world_path);
            println!("  window_position={:?}", settings.window);

            let state = Arc::new(RwLock::new(AppState {
                settings,
                advancement_manager: AdvancementManager::new(),
                advancement_data: None,
                world_data: None,
                data_versions: DataVersions { advancement: None, world: None },
                world_watcher: None,
                watcher: None,
                server_handle: None,
            }));

            app.manage(state);

            let app4 = app_handle.clone();
            window::start_window_watcher(app4);

            let app2 = app_handle.clone();
            tauri::async_runtime::spawn(async move {
                // Give settings time to load
                tokio::time::sleep(Duration::from_millis(100)).await;
                
                let state = app2.state::<State>();
                let instance_path = {
                    let app_state = state.read().await;
                    app_state.settings.instance_path.clone()
                };
                
                if let Some(instance_path) = instance_path {
                    let saves_path = instance_path.join("saves");
                    if let Ok(handle) = crate::window::start_world_watcher(app2.clone(), saves_path).await {
                        let mut app_state = state.write().await;
                        app_state.world_watcher = Some(handle);
                    }
                }
            });

            let app3 = app_handle.clone();
            tauri::async_runtime::spawn(async move {
                let state = app3.state::<State>();
                
                let app4 = app3.clone();
                let handle = tauri::async_runtime::spawn(async move {
                    if let Err(e) = crate::server::start_http_server(app4).await {
                        eprintln!("Failed to start overlay server: {}", e);
                    }
                });
                
                {
                    let mut app_state = state.write().await;
                    app_state.server_handle = Some(handle);
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

async fn load_saved_settings(app: &tauri::AppHandle) {
    let state = app.state::<State>();
    let settings = {
        let app_state = state.read().await; // drop this bad boy
        app_state.settings.clone()
    };

    if let (Some(jar), Some(instance)) = (&settings.jar_path, &settings.instance_path) {
        println!("Attempting to load from saved jar/instance paths...");
        update_instance(app, &jar.to_string_lossy(), &instance.to_string_lossy()).await;
    } else {
        println!("No saved jar/instance paths found");
    }

    if let Some(world) = &settings.world_path {
        println!("Attempting to load from saved world path...");
        update_world(app, &world.to_string_lossy()).await;
    } else {
        println!("No saved world path found");
    }
}