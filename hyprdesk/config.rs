// App settings, saved in ~/.config/hyprdesk/config.json.
// Ajustes de la app, guardados en ~/.config/hyprdesk/config.json.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Config {
    pub brightness: u32,
    pub night_mode: bool,
    pub night_temp: u32,
    pub app_lang: String,
    pub opacity_active: f64,
    pub opacity_inactive: f64,
    pub dynamic_border_color: bool,
    pub wallust_active: Vec<String>,
    pub wallust_inactive: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            brightness: 100,
            night_mode: false,
            night_temp: 4000,
            app_lang: detect_system_lang(),
            opacity_active: 1.0,
            opacity_inactive: 0.9,
            dynamic_border_color: false,
            wallust_active: vec!["color4".into()],
            wallust_inactive: vec!["color8".into()],
        }
    }
}

fn detect_system_lang() -> String {
    let lang = std::env::var("LANG")
        .or_else(|_| std::env::var("LANGUAGE"))
        .unwrap_or_default();
    if lang.to_lowercase().starts_with("es") {
        "es".into()
    } else {
        "en".into()
    }
}

pub fn home_dir() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/tmp".into()))
}

pub fn config_dir() -> PathBuf {
    home_dir().join(".config").join("hyprdesk")
}

pub fn hypr_dir() -> PathBuf {
    home_dir().join(".config").join("hypr")
}

pub fn startup_script() -> PathBuf {
    hypr_dir().join("hyprdesk-startup.sh")
}

pub fn load_config() -> Config {
    let path = config_dir().join("config.json");
    let json = fs::read_to_string(&path).unwrap_or_default();
    if let Ok(saved) = serde_json::from_str::<serde_json::Value>(&json) {
        let defaults = Config::default();
        return Config {
            brightness: saved["brightness"].as_u64().unwrap_or(defaults.brightness as u64) as u32,
            night_mode: saved["night_mode"].as_bool().unwrap_or(defaults.night_mode),
            night_temp: saved["night_temp"].as_u64().unwrap_or(defaults.night_temp as u64) as u32,
            app_lang: saved["app_lang"].as_str().unwrap_or(&defaults.app_lang).to_string(),
            opacity_active: saved["opacity_active"].as_f64().unwrap_or(defaults.opacity_active),
            opacity_inactive: saved["opacity_inactive"].as_f64().unwrap_or(defaults.opacity_inactive),
            dynamic_border_color: saved["dynamic_border_color"]
                .as_bool()
                .unwrap_or(defaults.dynamic_border_color),
            wallust_active: string_list(&saved["wallust_active"]).unwrap_or(defaults.wallust_active),
            wallust_inactive: string_list(&saved["wallust_inactive"]).unwrap_or(defaults.wallust_inactive),
        };
    }
    Config::default()
}

fn string_list(value: &serde_json::Value) -> Option<Vec<String>> {
    let list: Vec<String> = value
        .as_array()?
        .iter()
        .filter_map(|item| item.as_str().map(str::to_string))
        .collect();
    (!list.is_empty()).then_some(list)
}

pub fn save_config(config: &Config) {
    let dir = config_dir();
    let _ = fs::create_dir_all(&dir);
    if let Ok(json) = serde_json::to_string_pretty(config) {
        let _ = fs::write(dir.join("config.json"), json);
    }
}
