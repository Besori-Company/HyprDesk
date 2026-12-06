// Config format Hyprland loads: hyprlang (.conf) or Lua.
// Formato de config que carga Hyprland: hyprlang (.conf) o Lua.

use crate::config::hypr_dir;
use std::process::Command;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provider {
    Hyprlang,
    Lua,
}

impl Provider {
    pub fn managed_file_name(self) -> &'static str {
        match self {
            Provider::Hyprlang => "hyprdesk.conf",
            Provider::Lua => "hyprdesk.lua",
        }
    }

    pub fn main_file_name(self) -> &'static str {
        match self {
            Provider::Hyprlang => "hyprland.conf",
            Provider::Lua => "hyprland.lua",
        }
    }

    pub fn opposite(self) -> Provider {
        match self {
            Provider::Hyprlang => Provider::Lua,
            Provider::Lua => Provider::Hyprlang,
        }
    }

    pub fn comment_prefix(self) -> &'static str {
        match self {
            Provider::Hyprlang => "#",
            Provider::Lua => "--",
        }
    }
}

// Asks the running Hyprland, files are a fallback / Pregunta al Hyprland en marcha, los ficheros son el respaldo
pub fn detect_provider() -> Provider {
    let running = Command::new("hyprctl")
        .args(["status", "-j"])
        .output()
        .ok()
        .and_then(|output| serde_json::from_slice::<serde_json::Value>(&output.stdout).ok())
        .and_then(|status| status["configProvider"].as_str().map(str::to_string));
    match running.as_deref() {
        Some("lua") => Provider::Lua,
        Some("hyprlang") => Provider::Hyprlang,
        _ if hypr_dir().join("hyprland.lua").exists() => Provider::Lua,
        _ => Provider::Hyprlang,
    }
}
