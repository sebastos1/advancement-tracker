use tauri::Manager;
use anyhow::Result;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppSettings {
    pub jar_path: Option<PathBuf>,
    pub instance_path: Option<PathBuf>, 
    pub world_path: Option<PathBuf>,
    pub window: Option<WindowPos>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowPos {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl AppSettings {
    pub fn load(app: &tauri::AppHandle) -> Self {
        let app_data_dir = app.path().app_data_dir().expect("Failed to get app data dir");
        let settings_path = app_data_dir.join("settings.json");
        
        if settings_path.exists() {
            if let Ok(content) = std::fs::read_to_string(&settings_path) {
                if let Ok(settings) = serde_json::from_str(&content) {
                    return settings;
                }
            }
        }
        
        Self::default()
    }
    
    pub fn save(&self, app: &tauri::AppHandle) -> Result<()> {
        let app_data_dir = app.path().app_data_dir()?;
        std::fs::create_dir_all(&app_data_dir)?;
        
        let settings_path = app_data_dir.join("settings.json");
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(settings_path, content)?;
        
        Ok(())
    }
}