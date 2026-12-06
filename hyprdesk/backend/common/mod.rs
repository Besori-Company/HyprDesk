// Shared by the features: system helpers, Hyprland config, autostart and updates.
// Compartido por las funciones: utilidades del sistema, config de Hyprland, arranque y actualizaciones.

pub mod autostart;
pub mod hyprland;
pub mod system;
pub mod update;
pub mod window_state;

pub use window_state::WindowState;
