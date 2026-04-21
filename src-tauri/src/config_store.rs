use crate::models::SSHTunnelConfig;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use uuid::Uuid;

pub struct ConfigStore {
    path: PathBuf,
    configs: Mutex<Vec<SSHTunnelConfig>>,
}

impl ConfigStore {
    pub fn new() -> Self {
        let dir = dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("SSHTunnel");
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("tunnels.json");
        let configs = Self::load_from(&path);
        Self { path, configs: Mutex::new(configs) }
    }

    fn load_from(path: &PathBuf) -> Vec<SSHTunnelConfig> {
        fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn list(&self) -> Vec<SSHTunnelConfig> {
        self.configs.lock().unwrap().clone()
    }

    pub fn get(&self, id: Uuid) -> Option<SSHTunnelConfig> {
        self.configs.lock().unwrap().iter().find(|c| c.id == id).cloned()
    }

    pub fn add(&self, config: SSHTunnelConfig) {
        self.configs.lock().unwrap().push(config);
        self.save();
    }

    pub fn update(&self, config: SSHTunnelConfig) {
        let mut configs = self.configs.lock().unwrap();
        if let Some(idx) = configs.iter().position(|c| c.id == config.id) {
            configs[idx] = config;
        }
        drop(configs);
        self.save();
    }

    pub fn delete(&self, id: Uuid) {
        self.configs.lock().unwrap().retain(|c| c.id != id);
        self.save();
    }

    fn save(&self) {
        if let Ok(data) = serde_json::to_string_pretty(&*self.configs.lock().unwrap()) {
            let _ = fs::write(&self.path, data);
        }
    }
}
