use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub launch_at_login: bool,
    pub open_manager_on_launch: bool,
    pub auto_check_for_updates: bool,
    pub language: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            launch_at_login: false,
            // First-run default is to open the manager window so new users see
            // the UI. Once the user toggles it off we persist that choice.
            open_manager_on_launch: true,
            auto_check_for_updates: true,
            language: "system".to_string(),
        }
    }
}

pub struct AppSettings {
    path: PathBuf,
    settings: Mutex<Settings>,
}

impl AppSettings {
    pub fn new() -> Self {
        let dir = dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("SSHTunnel");
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("settings.json");
        let settings = fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        Self { path, settings: Mutex::new(settings) }
    }

    pub fn get(&self) -> Settings {
        self.settings.lock().unwrap().clone()
    }

    pub fn set(&self, settings: Settings) {
        *self.settings.lock().unwrap() = settings;
        self.save();
    }

    fn save(&self) {
        if let Ok(data) = serde_json::to_string_pretty(&*self.settings.lock().unwrap()) {
            let _ = fs::write(&self.path, data);
        }
    }
}
