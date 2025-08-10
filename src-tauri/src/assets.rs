use tauri::Manager;
use base64::Engine;
use serde_json::Value;
use serde::{Deserialize, Serialize};

// could be a command i guezzzzzzzzzzzzzzzzzzzzzzzzzzz
pub async fn cache_world_icon(app: &tauri::AppHandle, world_id: &str, world_path: &str) {
    if let Ok(app_data_dir) = app.path().app_data_dir() {
        let cache_dir = app_data_dir.join("world").join(world_id);
        
        if let Ok(_) = std::fs::create_dir_all(&cache_dir) {
            let source_icon = std::path::Path::new(world_path).join("icon.png");
            let cached_icon = cache_dir.join("icon.png");
            
            if source_icon.exists() {
                if let Ok(_) = std::fs::copy(&source_icon, &cached_icon) {
                    println!("✓ Cached world icon for world ID: {}", world_id);
                } else {
                    println!("✗ Failed to copy world icon");
                }
            } else {
                println!("! No world icon found");
            }
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct PlayerData {
    name: String,
    face_url: String,
}

#[tauri::command]
pub async fn get_player_data(app: tauri::AppHandle, uuid: String) -> Result<PlayerData, String> {
    let app_data_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let players_dir = app_data_dir.join("players");
    let player_file = players_dir.join(format!("{}.json", uuid));
    
    // check cache
    if player_file.exists() {
        let data = std::fs::read_to_string(&player_file).map_err(|e| e.to_string())?;
        if let Ok(player_data) = serde_json::from_str::<PlayerData>(&data) {
            return Ok(player_data);
        }
    }
    
    // get username and face
    let username_url = format!("https://api.minecraftservices.com/minecraft/profile/lookup/{}", uuid);
    let username_response = reqwest::get(&username_url).await.map_err(|e| e.to_string())?;
    let username_json: Value = username_response.json().await.map_err(|e| e.to_string())?;
    
    let name = username_json.get("name").and_then(|n| n.as_str()).unwrap_or("Unknown").to_string();
    
    let face_url = format!("https://mc-heads.net/avatar/{}/8", uuid);
    let face_response = reqwest::get(&face_url).await.map_err(|e| e.to_string())?;
    let face_bytes = face_response.bytes().await.map_err(|e| e.to_string())?;
    let face_base64 = format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(&face_bytes));
    
    let player_data = PlayerData {
        name,
        face_url: face_base64,
    };
    
    // cache
    std::fs::create_dir_all(&players_dir).map_err(|e| e.to_string())?;
    let json_data = serde_json::to_string_pretty(&player_data).map_err(|e| e.to_string())?;
    std::fs::write(&player_file, json_data).map_err(|e| e.to_string())?;
    
    println!("✓ Cached player data for {} ({})", player_data.name, uuid);
    
    Ok(player_data)
}