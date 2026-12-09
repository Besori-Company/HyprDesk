// HyprDesk's saved Hyprland settings (~/.config/hyprdesk/hypr.json).
// Ajustes de Hyprland guardados por HyprDesk (~/.config/hyprdesk/hypr.json).

use super::config_file::write_atomic;
use crate::config::config_dir;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const LAYOUT_VERSION: u32 = 2;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct MonitorRule {
    pub name: String,
    pub mode: String,
    pub x: i32,
    pub y: i32,
    pub scale: f64,
    pub transform: u32,
    // Monitor it shows the same as, if any / Monitor del que muestra lo mismo, si lo hay
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mirror: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AppOpacity {
    pub app: String,
    pub active: f64,
}

// None or empty: the user's config decides / None o vacío: decide la config del usuario
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct HyprState {
    pub monitors: Vec<MonitorRule>,
    pub primary: Option<String>,
    pub opacity_active: Option<f64>,
    pub opacity_inactive: Option<f64>,
    pub app_opacity: Vec<AppOpacity>,
    pub border_size: Option<u32>,
    pub rounding: Option<u32>,
    // 6 lowercase hex digits, no '#' / 6 dígitos hex en minúscula, sin '#'
    pub active_border_color: Option<String>,
    pub inactive_border_color: Option<String>,
    // Extra gradient colors and angle in degrees / Colores extra del degradado y ángulo en grados
    pub active_border_extra: Vec<String>,
    pub inactive_border_extra: Vec<String>,
    pub active_border_angle: Option<u32>,
    pub inactive_border_angle: Option<u32>,
    pub gaps_in: Option<u32>,
    pub gaps_out: Option<u32>,
    pub blur: Option<bool>,
    pub shadow: Option<bool>,
    pub dim_inactive: Option<bool>,
    pub autostart: Option<String>,
    pub layout_version: u32,
}

impl HyprState {
    pub fn set_monitor(&mut self, rule: MonitorRule) {
        match self.monitors.iter_mut().find(|existing| existing.name == rule.name) {
            Some(existing) => *existing = rule,
            None => self.monitors.push(rule),
        }
    }

    pub fn set_app_opacity(&mut self, app: &str, active: f64) {
        match self.app_opacity.iter_mut().find(|rule| rule.app == app) {
            Some(rule) => rule.active = active,
            None => self.app_opacity.push(AppOpacity {
                app: app.to_string(),
                active,
            }),
        }
    }
}

fn state_path(dir: &Path) -> PathBuf {
    dir.join("hypr.json")
}

pub fn load_state_from(dir: &Path) -> HyprState {
    fs::read_to_string(state_path(dir))
        .ok()
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

pub fn save_state_to(dir: &Path, state: &HyprState) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let json = serde_json::to_string_pretty(state).map_err(io::Error::other)?;
    write_atomic(&state_path(dir), &json)
}

pub fn load_state() -> HyprState {
    load_state_from(&config_dir())
}
