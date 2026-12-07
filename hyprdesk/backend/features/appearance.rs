// Appearance: window borders, gaps, effects and the light/dark theme.
// Apariencia: bordes de ventana, espacios, efectos y el tema claro/oscuro.

use crate::backend::common::WindowState;
use crate::backend::common::hyprland::{self, Reload};
use crate::config::{home_dir, hypr_dir};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::SystemTime;

// ── Window borders / Bordes de ventanas ──────────────────────

pub struct BorderSettings {
    pub border_size: u32,
    pub rounding: u32,
}

// What the session uses now / Lo que usa la sesión ahora
pub fn current_border_settings() -> BorderSettings {
    BorderSettings {
        border_size: hyprland::int_option("general:border_size").unwrap_or(1).max(0) as u32,
        rounding: hyprland::int_option("decoration:rounding").unwrap_or(10).max(0) as u32,
    }
}

pub fn set_border_size(value: u32) -> Result<(), String> {
    hyprland::update(
        |state| state.border_size = Some(value),
        hyprland::border_lines,
        Reload::ConfigOnly,
    )
}

pub fn set_rounding(value: u32) -> Result<(), String> {
    hyprland::update(
        |state| state.rounding = Some(value),
        hyprland::border_lines,
        Reload::ConfigOnly,
    )
}

// ── Gaps and effects / Espacios y efectos ───────────────────

pub struct LayoutSettings {
    pub gaps_in: u32,
    pub gaps_out: u32,
    pub blur: bool,
    pub shadow: bool,
    pub dim_inactive: bool,
}

pub fn current_layout_settings() -> LayoutSettings {
    LayoutSettings {
        gaps_in: hyprland::gap_option("general:gaps_in").unwrap_or(5).max(0) as u32,
        gaps_out: hyprland::gap_option("general:gaps_out").unwrap_or(20).max(0) as u32,
        blur: hyprland::bool_option("decoration:blur:enabled").unwrap_or(true),
        shadow: hyprland::bool_option("decoration:shadow:enabled").unwrap_or(true),
        dim_inactive: hyprland::bool_option("decoration:dim_inactive").unwrap_or(false),
    }
}

// Space between windows, or between windows and the screen edge / Espacio entre ventanas, o entre ventanas y el borde de la pantalla
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gaps {
    Inner,
    Outer,
}

pub fn set_gaps(gaps: Gaps, value: u32) -> Result<(), String> {
    hyprland::update(
        |state| match gaps {
            Gaps::Inner => state.gaps_in = Some(value),
            Gaps::Outer => state.gaps_out = Some(value),
        },
        hyprland::layout_lines,
        Reload::ConfigOnly,
    )
}

#[derive(Clone, Copy, Debug)]
pub enum Effect {
    Blur,
    Shadow,
    DimInactive,
}

pub fn set_effect(effect: Effect, on: bool) -> Result<(), String> {
    hyprland::update(
        |state| match effect {
            Effect::Blur => state.blur = Some(on),
            Effect::Shadow => state.shadow = Some(on),
            Effect::DimInactive => state.dim_inactive = Some(on),
        },
        hyprland::layout_lines,
        Reload::ConfigOnly,
    )
}

// Colors the session uses now; only for the preview / Colores que usa la sesión ahora; solo para la vista previa
pub struct LiveBorderColors {
    pub active: Option<String>,
    pub inactive: Option<String>,
}

pub fn live_border_colors() -> LiveBorderColors {
    LiveBorderColors {
        active: hyprland::color_option("general:col.active_border"),
        inactive: hyprland::color_option("general:col.inactive_border"),
    }
}

// Saved gradients; hyprctl can't read them back / Degradados guardados; hyprctl no los devuelve
pub struct BorderGradient {
    pub colors: Vec<String>,
    pub angle: u32,
}

pub struct BorderGradients {
    pub active: BorderGradient,
    pub inactive: BorderGradient,
}

pub fn saved_border_gradients() -> BorderGradients {
    let state = hyprland::load_state();
    let build = |first: Option<String>, extra: Vec<String>, angle: Option<u32>| BorderGradient {
        colors: first.into_iter().chain(extra).collect(),
        angle: angle.unwrap_or(45),
    };
    BorderGradients {
        active: build(
            state.active_border_color,
            state.active_border_extra,
            state.active_border_angle,
        ),
        inactive: build(
            state.inactive_border_color,
            state.inactive_border_extra,
            state.inactive_border_angle,
        ),
    }
}

// Rejects any invalid color / Rechaza cualquier color no válido
pub fn set_border_gradient(window: WindowState, colors: &[String], angle: u32) -> Result<(), String> {
    let mut valid_colors = Vec::new();
    for hex in colors {
        let hex = hex.trim().trim_start_matches('#').to_lowercase();
        if !hyprland::valid_hex_color(&hex) {
            return Err(format!("invalid color: {hex}"));
        }
        valid_colors.push(hex);
    }
    let Some((first, extra)) = valid_colors.split_first() else {
        return Err("no colors".into());
    };
    let (first, extra) = (first.clone(), extra.to_vec());
    let angle = angle % 360;
    hyprland::update(
        move |state| match window {
            WindowState::Active => {
                state.active_border_color = Some(first);
                state.active_border_extra = extra;
                state.active_border_angle = Some(angle);
            }
            WindowState::Inactive => {
                state.inactive_border_color = Some(first);
                state.inactive_border_extra = extra;
                state.inactive_border_angle = Some(angle);
            }
        },
        hyprland::border_lines,
        Reload::ConfigOnly,
    )
}

// ── Wallust (wallpaper colors) / Wallust (colores del fondo) ──

fn wallust_targets() -> Vec<PathBuf> {
    let config_dir = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".config"));
    let Ok(content) = fs::read_to_string(config_dir.join("wallust").join("wallust.toml")) else {
        return Vec::new();
    };
    let pattern = regex::Regex::new(r#"(?m)^\s*([\w-]+)(?:\.target\s*=|\s*=\s*\{[^}\n]*\btarget\s*=)\s*['"]([^'"]+)['"]"#)
        .expect("valid regex");
    let mut targets: Vec<(bool, PathBuf)> = pattern
        .captures_iter(&content)
        .map(|found| {
            let path = expand_home(&found[2]);
            let is_hypr = found[1].contains("hypr") || found[2].contains("hypr");
            (is_hypr, path)
        })
        .collect();
    targets.sort_by_key(|(is_hypr, _)| !is_hypr);
    targets.into_iter().map(|(_, path)| path).collect()
}

fn expand_home(path: &str) -> PathBuf {
    match path.strip_prefix("~/") {
        Some(rest) => home_dir().join(rest),
        None => PathBuf::from(path),
    }
}

// First file with a palette / Primer archivo con paleta
fn wallust_colors_path() -> Option<PathBuf> {
    wallust_targets()
        .into_iter()
        .chain([
            hypr_dir().join("wallust").join("wallust-hyprland.conf"),
            home_dir().join(".cache").join("wal").join("colors.json"),
        ])
        .find(|path| parse_palette(&fs::read_to_string(path).unwrap_or_default()).len() >= 8)
}

pub fn wallust_available() -> bool {
    wallust_colors_path().is_some()
}

pub fn wallust_mtime() -> Option<SystemTime> {
    fs::metadata(wallust_colors_path()?).ok()?.modified().ok()
}

// Any common template format / Cualquier formato de plantilla habitual
fn parse_palette(content: &str) -> HashMap<usize, String> {
    let pattern = regex::Regex::new(
        r#"(?i)\bcolor(\d{1,2})\b["']?\s*[:=]?\s*["']?(?:#|rgba?\(|0x[0-9a-f]{2})([0-9a-f]{6})"#,
    )
    .expect("valid regex");
    let mut colors = HashMap::new();
    for found in pattern.captures_iter(content) {
        let Ok(index) = found[1].parse::<usize>() else {
            continue;
        };
        if index < 16 {
            colors.entry(index).or_insert_with(|| found[2].to_lowercase());
        }
    }
    colors
}

// Wallpaper palette / Paleta del fondo
pub fn wallust_palette() -> Vec<(String, String)> {
    let content = wallust_colors_path()
        .and_then(|path| fs::read_to_string(path).ok())
        .unwrap_or_default();
    let mut colors = parse_palette(&content);
    (0..16)
        .filter_map(|index| Some((format!("color{index}"), colors.remove(&index)?)))
        .collect()
}

// ── System theme / Tema del sistema ──────────────────────────
// GTK and Qt apps follow this setting / Las apps GTK y Qt siguen este ajuste

pub fn gsettings_available() -> bool {
    Command::new("which")
        .arg("gsettings")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

pub fn system_theme_is_dark() -> bool {
    Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "color-scheme"])
        .output()
        .ok()
        .map(|output| String::from_utf8_lossy(&output.stdout).contains("dark"))
        .unwrap_or(false)
}

pub fn set_system_theme(dark: bool) -> bool {
    let scheme = if dark { "prefer-dark" } else { "prefer-light" };
    Command::new("gsettings")
        .args(["set", "org.gnome.desktop.interface", "color-scheme", scheme])
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::parse_palette;

    #[test]
    fn reads_the_usual_template_formats() {
        let samples = [
            "$color0 = rgb(FAFFFF)\n$color1 = rgba(465f5fff)",
            "color0 #fafffF\ncolor1   #465F5F",
            r##"{"colors": {"color0": "#faffff", "color1": "#465f5f"}}"##,
            "@define-color color0 #faffff;\n@define-color color1 #465f5f;",
            "--color0: 0xfffaffff;\n--color1: 0xff465f5f;",
        ];
        for sample in samples {
            let colors = parse_palette(sample);
            assert_eq!(colors.get(&0).map(String::as_str), Some("faffff"), "{sample}");
            assert_eq!(colors.get(&1).map(String::as_str), Some("465f5f"), "{sample}");
        }
    }

    #[test]
    fn ignores_other_color_names() {
        let colors = parse_palette("active_border_color #ff0000\nbackground #00ff00\ncolor16 #0000ff");
        assert!(colors.is_empty());
    }
}
