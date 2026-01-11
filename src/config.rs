use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct Config {
    pub db_path: String,
    pub keyfile_path: String,
    pub remember_paths: bool,
    pub clipboard_timeout: u64,
}

impl Config {
    pub fn load() -> Self {
        if let Some(config_path) = Self::get_config_path() {
            if let Ok(contents) = fs::read_to_string(config_path) {
                if let Ok(config) = serde_json::from_str(&contents) {
                    return config;
                }
            }
        }
        // Default values
        Self {
            db_path: String::new(),
            keyfile_path: String::new(),
            remember_paths: true,
            clipboard_timeout: 45,
        }
    }

    pub fn save(&self) {
        if let Some(config_path) = Self::get_config_path() {
            if let Some(parent) = config_path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if let Ok(json) = serde_json::to_string_pretty(self) {
                let _ = fs::write(config_path, json);
            }
        }
    }

    fn get_config_path() -> Option<PathBuf> {
        dirs::config_dir().map(|mut path| {
            path.push("keepasstui");
            path.push("config.json");
            path
        })
    }
}
