// Monitors: reads them from hyprctl and saves layout and primary monitor.
// Monitores: los lee de hyprctl y guarda la disposición y el monitor principal.

use crate::backend::common::hyprland::{self, MonitorRule, Provider, Reload};
use serde::Deserialize;
use std::collections::HashMap;
use std::process::{Command, Stdio};

pub const TRANSFORMS_EN: &[&str] = &[
    "Normal",
    "90°",
    "180°",
    "270°",
    "Flipped",
    "Flipped 90°",
    "Flipped 180°",
    "Flipped 270°",
];
pub const TRANSFORMS_ES: &[&str] = &[
    "Normal",
    "90°",
    "180°",
    "270°",
    "Espejado",
    "Espejado 90°",
    "Espejado 180°",
    "Espejado 270°",
];
pub const SCALE_PRESETS: &[f64] = &[0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0];

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Monitor {
    pub name: String,
    // In hyprctl's JSON, unused in the UI / En el JSON de hyprctl, sin uso en la UI
    #[allow(dead_code)]
    pub description: Option<String>,
    #[allow(dead_code)]
    pub model: Option<String>,
    pub width: i32,
    pub height: i32,
    pub refresh_rate: f64,
    pub x: i32,
    pub y: i32,
    pub scale: f64,
    pub transform: i32,
    #[serde(default)]
    pub available_modes: Vec<String>,
    // "none" or the monitor it mirrors / "none" o el monitor que replica
    #[serde(default)]
    pub mirror_of: String,
    #[serde(default)]
    pub disabled: bool,
}

impl Monitor {
    // The monitor it shows the same as / El monitor del que muestra lo mismo
    pub fn mirror_source(&self) -> Option<String> {
        match self.mirror_of.as_str() {
            "" | "none" => None,
            source => Some(source.to_string()),
        }
    }

    // Size after scale and rotation / Tamaño tras escala y rotación
    pub fn logical_size(&self) -> (i32, i32) {
        let scale = if self.scale > 0.0 { self.scale } else { 1.0 };
        let width = (self.width as f64 / scale).round() as i32;
        let height = (self.height as f64 / scale).round() as i32;
        let rotated = self.transform % 2 == 1;
        if rotated { (height, width) } else { (width, height) }
    }
}

// Names of the monitors that `name` would overlap at (x, y) / Nombres de los monitores que `name` taparía en (x, y)
pub fn overlapping_monitors(
    monitors: &[Monitor],
    positions: &HashMap<String, (i32, i32)>,
    name: &str,
    x: i32,
    y: i32,
) -> Vec<String> {
    let Some((width, height)) = monitors.iter().find(|m| m.name == name).map(Monitor::logical_size) else {
        return Vec::new();
    };
    monitors
        .iter()
        .filter(|other| other.name != name && other.mirror_source().is_none())
        .filter(|other| {
            let (other_x, other_y) = positions.get(&other.name).copied().unwrap_or((other.x, other.y));
            let (other_width, other_height) = other.logical_size();
            let apart = x + width <= other_x
                || x >= other_x + other_width
                || y + height <= other_y
                || y >= other_y + other_height;
            !apart
        })
        .map(|other| other.name.clone())
        .collect()
}

// With "all", so mirrored monitors show up too / Con "all", así salen también los replicados
pub fn connected_monitors() -> Vec<Monitor> {
    let Ok(output) = Command::new("hyprctl").args(["monitors", "all", "-j"]).output() else {
        return Vec::new();
    };
    let monitors: Vec<Monitor> = serde_json::from_str(&String::from_utf8_lossy(&output.stdout)).unwrap_or_default();
    monitors
        .into_iter()
        .filter(|monitor| !monitor.disabled || monitor.mirror_source().is_some())
        .collect()
}

// "1920x1080@60.00Hz" -> "1920×1080 @ 60 Hz"
pub fn mode_label(mode: &str) -> String {
    let parts: Vec<&str> = mode.split('@').collect();
    if parts.len() == 2 {
        let resolution = parts[0].replace('x', "×");
        let refresh = parts[1].replace("Hz", "").trim().to_string();
        if let Ok(hz) = refresh.parse::<f64>() {
            let hz_text = if hz == hz.floor() {
                format!("{}", hz as i64)
            } else {
                format!("{hz:.2}")
            };
            return format!("{resolution} @ {hz_text} Hz");
        }
    }
    mode.to_string()
}

// "1920x1080@60.00Hz" -> (1920, 1080)
pub fn mode_size(mode: &str) -> Option<(i32, i32)> {
    let (resolution, _) = mode.split_once('@')?;
    let (width, height) = resolution.split_once('x')?;
    Some((width.trim().parse().ok()?, height.trim().parse().ok()?))
}

pub fn current_mode(monitor: &Monitor) -> String {
    format!("{}x{}@{:.2}Hz", monitor.width, monitor.height, monitor.refresh_rate)
}

pub fn closest_scale_index(value: f64) -> u32 {
    SCALE_PRESETS
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| ((*a - value).abs()).partial_cmp(&((*b - value).abs())).unwrap())
        .map(|(index, _)| index as u32)
        .unwrap_or(2)
}

pub fn monitor_rule(
    name: &str,
    mode: &str,
    (x, y): (i32, i32),
    scale: f64,
    transform: u32,
    mirror: Option<String>,
) -> MonitorRule {
    MonitorRule {
        name: name.to_string(),
        mode: mode.to_string(),
        x,
        y,
        scale,
        transform,
        mirror,
    }
}

// All monitors in one write, so a single reload / Todos los monitores en una escritura, así una sola recarga
pub fn apply_monitor_rules(rules: Vec<MonitorRule>) -> Result<(), String> {
    let live = rules.clone();
    hyprland::update(
        |state| {
            for rule in rules {
                state.set_monitor(rule);
            }
        },
        |provider, _| live.iter().map(|rule| hyprland::monitor_line(provider, rule)).collect(),
        Reload::WithMonitors,
    )
}

pub fn set_primary_monitor(name: &str) -> Result<(), String> {
    hyprland::update(
        |state| state.primary = Some(name.to_string()),
        |provider, _| vec![hyprland::primary_line(provider, name)],
        Reload::ConfigOnly,
    )?;
    move_workspace_one(name);
    Ok(())
}

// Moves workspace 1 now, not at next login / Mueve el espacio 1 ya, no en el próximo inicio
fn move_workspace_one(name: &str) {
    let args = match hyprland::detect_provider() {
        Provider::Hyprlang => vec![
            "dispatch".to_string(),
            "moveworkspacetomonitor".to_string(),
            format!("1 {name}"),
        ],
        Provider::Lua => vec![
            "eval".to_string(),
            format!(
                "hl.dispatch(hl.dsp.workspace.move({{ workspace = \"1\", monitor = {} }}))",
                hyprland::lua_string(name)
            ),
        ],
    };
    let _ = Command::new("hyprctl")
        .args(&args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

pub fn primary_monitor_name() -> Option<String> {
    hyprland::workspace_one_monitor()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn monitor(name: &str, x: i32, y: i32, width: i32, height: i32) -> Monitor {
        Monitor {
            name: name.to_string(),
            description: None,
            model: None,
            width,
            height,
            refresh_rate: 60.0,
            x,
            y,
            scale: 1.0,
            transform: 0,
            available_modes: Vec::new(),
            mirror_of: "none".to_string(),
            disabled: false,
        }
    }

    fn layout(monitors: Vec<Monitor>) -> (Vec<Monitor>, HashMap<String, (i32, i32)>) {
        let positions = monitors.iter().map(|m| (m.name.clone(), (m.x, m.y))).collect();
        (monitors, positions)
    }

    fn pair() -> (Vec<Monitor>, HashMap<String, (i32, i32)>) {
        layout(vec![
            monitor("DP-1", 0, 0, 1920, 1080),
            monitor("HDMI-A-1", 1920, 0, 1920, 1080),
        ])
    }

    #[test]
    fn touching_edges_are_not_an_overlap() {
        let (monitors, positions) = pair();
        assert!(overlapping_monitors(&monitors, &positions, "DP-1", 0, 0).is_empty());
        assert!(overlapping_monitors(&monitors, &positions, "DP-1", 1920, 1080).is_empty());
    }

    #[test]
    fn a_single_pixel_of_overlap_is_reported() {
        let (monitors, positions) = pair();
        assert_eq!(
            overlapping_monitors(&monitors, &positions, "DP-1", 1919, 0),
            ["HDMI-A-1"]
        );
        assert_eq!(
            overlapping_monitors(&monitors, &positions, "DP-1", 2000, 500),
            ["HDMI-A-1"]
        );
    }

    #[test]
    fn a_rotated_monitor_uses_its_swapped_size() {
        let (mut monitors, positions) = pair();
        monitors[0].transform = 1;
        assert!(overlapping_monitors(&monitors, &positions, "DP-1", 840, 0).is_empty());
        assert_eq!(
            overlapping_monitors(&monitors, &positions, "DP-1", 841, 0),
            ["HDMI-A-1"]
        );
    }

    #[test]
    fn a_scaled_monitor_takes_its_logical_room() {
        let mut screen = monitor("DP-1", 0, 0, 3840, 2160);
        screen.scale = 2.0;
        assert_eq!(screen.logical_size(), (1920, 1080));
        screen.transform = 1;
        assert_eq!(screen.logical_size(), (1080, 1920));
    }

    #[test]
    fn scale_is_taken_into_account_before_reporting_a_clash() {
        let mut big = monitor("DP-1", 0, 0, 3840, 2160);
        big.scale = 2.0;
        let (monitors, positions) = layout(vec![big, monitor("HDMI-A-1", 1920, 0, 1920, 1080)]);
        assert!(overlapping_monitors(&monitors, &positions, "DP-1", 0, 0).is_empty());
        assert_eq!(overlapping_monitors(&monitors, &positions, "DP-1", 1, 0), ["HDMI-A-1"]);
    }

    #[test]
    fn a_mirrored_monitor_never_blocks_a_position() {
        let (mut monitors, positions) = pair();
        monitors[1].mirror_of = "DP-1".to_string();
        assert!(overlapping_monitors(&monitors, &positions, "DP-1", 1920, 0).is_empty());
        assert_eq!(monitors[1].mirror_source().as_deref(), Some("DP-1"));
        assert_eq!(monitors[0].mirror_source(), None);
    }

    #[test]
    fn a_mode_string_gives_up_its_resolution() {
        assert_eq!(mode_size("1920x1080@60.00Hz"), Some((1920, 1080)));
        assert_eq!(mode_size("preferred"), None);
    }

    #[test]
    fn every_monitor_hit_at_once_is_named() {
        let (monitors, positions) = layout(vec![
            monitor("DP-1", 0, 0, 1920, 1080),
            monitor("HDMI-A-1", 1920, 0, 1920, 1080),
            monitor("DP-2", 3840, 0, 1920, 1080),
        ]);
        assert_eq!(
            overlapping_monitors(&monitors, &positions, "DP-1", 3000, 0),
            ["HDMI-A-1", "DP-2"]
        );
    }
}
