// Shared test fixtures / Datos de prueba compartidos

use super::hyprctl::{Compositor, Reload};
use super::provider::Provider;
use super::state::{AppOpacity, HyprState, LAYOUT_VERSION, MonitorRule};
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;

pub fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hyprdesk-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join(".config/hypr")).unwrap();
    dir
}

pub fn sample() -> HyprState {
    HyprState {
        monitors: vec![MonitorRule {
            name: "HDMI-A-1".into(),
            mode: "1920x1080@60.00Hz".into(),
            x: -1920,
            y: 0,
            scale: 1.0,
            transform: 3,
            mirror: None,
        }],
        primary: Some("HDMI-A-2".into()),
        opacity_active: Some(0.95),
        opacity_inactive: None,
        app_opacity: vec![AppOpacity {
            app: "org.gnome.Nautilus".into(),
            active: 0.9,
        }],
        border_size: Some(2),
        rounding: Some(8),
        active_border_color: Some("89b4fa".into()),
        inactive_border_color: None,
        autostart: Some("/home/u/.config/hypr/hyprdesk-startup.sh".into()),
        layout_version: LAYOUT_VERSION,
        ..Default::default()
    }
}

// Fake hyprctl, tests never touch the real session / hyprctl falso, los tests nunca tocan la sesión real
#[derive(Default)]
pub struct FakeHyprland {
    pub applied: RefCell<Vec<String>>,
    pub reloads: RefCell<u32>,
    pub reject: Option<String>,
    pub errors: Vec<String>,
}

impl Compositor for FakeHyprland {
    fn apply(&self, _: Provider, lines: &[String]) -> Result<(), String> {
        if let Some(message) = &self.reject {
            return Err(message.clone());
        }
        self.applied.borrow_mut().extend(lines.iter().cloned());
        Ok(())
    }
    fn reload(&self, _: Reload) {
        *self.reloads.borrow_mut() += 1;
    }
    fn errors(&self) -> Vec<String> {
        self.errors.clone()
    }
}
