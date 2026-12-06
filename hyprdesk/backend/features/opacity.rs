// Window opacity, global and per app.
// Opacidad de ventanas, global y por app.

use crate::backend::common::WindowState;
use crate::backend::common::hyprland::{self, Reload};
use std::process::Command;

pub use crate::backend::common::hyprland::AppOpacity;

pub fn hyprctl_available() -> bool {
    Command::new("which")
        .arg("hyprctl")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

// ── Global opacity / Opacidad global ─────────────────────────

pub struct Opacities {
    pub active: f64,
    pub inactive: f64,
}

// What the session uses now / Lo que usa la sesión ahora
pub fn current_opacities() -> Opacities {
    Opacities {
        active: hyprland::float_option("decoration:active_opacity").unwrap_or(1.0),
        inactive: hyprland::float_option("decoration:inactive_opacity").unwrap_or(0.9),
    }
}

pub fn set_opacity(window: WindowState, value: f64) -> Result<(), String> {
    let value = (value * 100.0).round() / 100.0;
    hyprland::update(
        |state| match window {
            WindowState::Active => state.opacity_active = Some(value),
            WindowState::Inactive => state.opacity_inactive = Some(value),
        },
        hyprland::opacity_lines,
        Reload::ConfigOnly,
    )
}

// ── Per-app opacity / Opacidad por app ───────────────────────

pub fn open_window_classes() -> Vec<String> {
    let Ok(output) = Command::new("hyprctl").args(["clients", "-j"]).output() else {
        return Vec::new();
    };
    let json = String::from_utf8_lossy(&output.stdout);
    let Ok(clients) = serde_json::from_str::<serde_json::Value>(&json) else {
        return Vec::new();
    };
    let mut classes: Vec<String> = clients
        .as_array()
        .map(|windows| {
            windows
                .iter()
                .filter_map(|window| window["class"].as_str().map(str::to_string))
                .filter(|class| !class.is_empty())
                .collect()
        })
        .unwrap_or_default();
    classes.sort();
    classes.dedup();
    classes
}

pub fn saved_app_opacities() -> Vec<AppOpacity> {
    hyprland::load_state().app_opacity
}

// Applied by the reload after writing / Se aplica con la recarga tras escribir
pub fn set_app_opacity(app_class: &str, opacity: f64) -> Result<(), String> {
    if !hyprland::valid_class(app_class) {
        return Err(format!("invalid window class: {app_class}"));
    }
    let opacity = (opacity * 100.0).round() / 100.0;
    hyprland::update(
        |state| state.set_app_opacity(app_class, opacity),
        |_, _| Vec::new(),
        Reload::ConfigOnly,
    )
}

pub fn remove_app_opacity(app_class: &str) -> Result<(), String> {
    hyprland::update(
        |state| state.app_opacity.retain(|rule| rule.app != app_class),
        |_, _| Vec::new(),
        Reload::ConfigOnly,
    )
}
