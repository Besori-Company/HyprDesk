// What every page can reach: saved config, toast, keep/revert countdown and conflicts.
// Lo que todas las páginas pueden usar: config guardada, aviso, cuenta atrás y conflictos.

use crate::backend::common::{autostart, hyprland};
use crate::config::{self, Config};
use crate::i18n::t;

// Seconds to keep or revert a change / Segundos para mantener o revertir un cambio
const CONFIRM_SECONDS: u32 = 15;

pub struct Shared {
    pub config: Config,
    pub toast: Option<String>,
    pub confirm_seconds_left: Option<u32>,
    // Settings the user's config overrides / Ajustes que pisa la config del usuario
    pub conflicts: hyprland::Conflicts,
}

impl Shared {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            toast: None,
            confirm_seconds_left: None,
            conflicts: hyprland::conflicts(),
        }
    }

    pub fn toast(&mut self, text: String) {
        self.toast = Some(text);
    }

    // Translated message plus the first line of the error / Mensaje traducido más la primera línea del error
    pub fn toast_error(&mut self, key: &str, error: &str) {
        let base = t(key);
        self.toast = Some(match error.lines().map(str::trim).find(|line| !line.is_empty()) {
            Some(line) => format!("{base}: {}", line.chars().take(120).collect::<String>()),
            None => base,
        });
    }

    // A change is waiting for keep/revert / Un cambio espera mantener/revertir
    pub fn start_countdown(&mut self) {
        self.confirm_seconds_left = Some(CONFIRM_SECONDS);
    }

    pub fn refresh_conflicts(&mut self) {
        self.conflicts = hyprland::conflicts();
    }

    pub fn save_config(&self) {
        config::save_config(&self.config);
    }

    // Saves config and startup script / Guarda la config y el script de arranque
    pub fn persist(&self) {
        config::save_config(&self.config);
        autostart::setup_autostart(&self.config);
    }
}
