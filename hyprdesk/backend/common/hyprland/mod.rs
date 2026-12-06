// Hyprland bridge: HyprDesk keeps its own hyprdesk.conf / hyprdesk.lua, generated from the saved state.
// Puente con Hyprland: HyprDesk mantiene su propio hyprdesk.conf / hyprdesk.lua, generado desde el estado guardado.

mod commit;
mod config_file;
mod conflicts;
mod hyprctl;
pub mod migration;
mod provider;
mod render;
mod state;

#[cfg(test)]
mod live_tests;
#[cfg(test)]
mod test_support;

pub use commit::update;
pub use conflicts::{Conflicts, conflicts};
pub use hyprctl::{Reload, bool_option, color_option, float_option, gap_option, int_option, workspace_one_monitor};
pub use provider::{Provider, detect_provider};
pub use render::{
    border_lines, layout_lines, lua_string, monitor_line, opacity_lines, primary_line, valid_class, valid_hex_color,
};
pub use state::{AppOpacity, MonitorRule, load_state};
