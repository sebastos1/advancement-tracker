use chrono::prelude::*;
use tokio::time::Duration;
use std::time::SystemTime;
use tauri::{async_runtime::JoinHandle, Emitter, Manager};
use std::{collections::HashMap, path::PathBuf};
use notify::{Watcher, RecursiveMode, Result as NotifyResult, Event, EventKind};

use crate::load::world::AdvancementProgress;

pub async fn start_file_watcher(app: tauri::AppHandle, world_path: PathBuf) -> anyhow::Result<JoinHandle<()>> {
    let handle = tauri::async_runtime::spawn(async move {
        let advancements_path = world_path.join("advancements");
        
        println!("[WATCHER] Waiting for advancements directory to be created: {:?}", advancements_path);
        while !advancements_path.exists() {
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        println!("[WATCHER] Advancements directory found, starting file watcher");
        
        let mut last_events: HashMap<PathBuf, SystemTime> = HashMap::new();
        let mut watcher = notify::recommended_watcher(move |res: NotifyResult<Event>| {
            match res {
                Ok(event) => {
                    match event.kind {
                        EventKind::Create(_) => "created",
                        EventKind::Modify(_) => "modified",
                        _ => return,
                    };
                    
                    let paths = event.paths.clone();
                    for path in paths {
                        let now = SystemTime::now();

                        if let Some(&last_time) = last_events.get(&path) {
                            if now.duration_since(last_time).unwrap_or(Duration::ZERO) < Duration::from_millis(50) {
                                continue;
                            }
                        }
                        
                        last_events.insert(path.clone(), now);

                        if path.extension().map_or(false, |ext| ext == "json") {
                            let filename_opt = path.file_stem().and_then(|f| f.to_str()).map(|s| s.to_string());
                            
                            if let Some(filename_string) = filename_opt {
                                println!("[{}] Processing advancement update for player: {}", Local::now().format("%H:%M:%S"), filename_string);
                                
                                let app_clone = app.clone();
                                tauri::async_runtime::spawn(async move {
                                    // i HATE using timeouts anywhere, but we should wait a tiny bit (to let it finish)
                                    // tokio::time::sleep(Duration::from_millis(100)).await;
                                    update_player_progress(app_clone, path, filename_string).await;
                                });
                            }
                        }
                    }
                }
                Err(e) => eprintln!("File watch error: {:?}", e),
            }
        }).expect("Failed to create file watcher");
        
        match watcher.watch(&advancements_path, RecursiveMode::NonRecursive) {
            Ok(_) => println!("[WATCHER] Now watching for changes in: {:?}", advancements_path),
            Err(e) => {
                eprintln!("Failed to start watching advancements directory: {}", e);
                return;
            }
        }
        
        std::future::pending::<()>().await;
    });
    
    Ok(handle)
}

async fn update_player_progress(app: tauri::AppHandle, file_path: PathBuf, player_uuid: String) {
    let state = app.state::<crate::State>();
    
    match crate::load::world::read_player_advancement_progress(&file_path, &player_uuid) {
        Ok((new_player_progress, player_timeline)) => {
            let mut app_state = state.write().await;
            
            let previous_progress = app_state.world_data.as_ref()
                .and_then(|wd| wd.progress.iter()
                    .filter_map(|(adv_id, players)| 
                        players.get(&player_uuid).map(|prog| (adv_id.clone(), prog.clone()))
                    )
                    .collect::<HashMap<String, AdvancementProgress>>()
                    .into()
                )
                .unwrap_or_default();
            
            let mut changed_advancements = HashMap::new();
            let mut new_timeline_entries = Vec::new();
            
            for (advancement_id, new_progress) in &new_player_progress {
                let has_changed = match previous_progress.get(advancement_id) {
                    Some(old_progress) => {
                        old_progress.done != new_progress.done ||
                        old_progress.completed_requirements != new_progress.completed_requirements
                    }
                    None => true,
                };
                
                if has_changed {
                    changed_advancements.insert(advancement_id.clone(), new_progress.clone());
                    
                    new_timeline_entries.extend(
                        player_timeline.iter()
                            .filter(|entry| entry.advancement_id == *advancement_id)
                            .cloned()
                    );
                }
            }
            
            if !changed_advancements.is_empty() {
                for (advancement_id, new_progress) in new_player_progress {
                    app_state.world_data.as_mut().unwrap().progress
                        .entry(advancement_id).or_insert_with(HashMap::new)
                        .insert(player_uuid.clone(), new_progress);
                }
                
                if let Some(world_data) = &mut app_state.world_data {
                    world_data.timeline.retain(|entry| 
                        entry.player_id != player_uuid || 
                        !changed_advancements.contains_key(&entry.advancement_id)
                    );
                    world_data.timeline.extend(new_timeline_entries.clone());
                    world_data.timeline.sort_by_key(|entry| entry.timestamp);
                }
                
                app_state.data_versions.world = Some(crate::load::hash());
                
                if let Err(e) = app.emit("progress_update", serde_json::json!({
                    "uuid": player_uuid,
                    "changed_progress": changed_advancements,
                    "new_timeline": new_timeline_entries,
                })) {
                    eprintln!("Failed to emit progress_update: {}", e);
                }
                
                println!("✓ Updated {} changed advancements for player: {}", 
                    changed_advancements.len(), player_uuid);
            } else {
                println!("↻ No changes detected for player: {}", player_uuid);
            }
        }
        Err(e) => {
            eprintln!("Failed to read advancement progress for {}: {}", player_uuid, e);
        }
    }
}