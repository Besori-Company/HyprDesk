// Talks to the running Hyprland through hyprctl.
// Habla con el Hyprland en marcha a través de hyprctl.

use super::provider::Provider;
use std::process::{Command, Stdio};

// What a reload re-reads / Qué relee una recarga
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reload {
    ConfigOnly,
    WithMonitors,
}

pub trait Compositor {
    // Err carries Hyprland's message / Err lleva el mensaje de Hyprland
    fn apply(&self, provider: Provider, lines: &[String]) -> Result<(), String>;
    fn reload(&self, reload: Reload);
    fn errors(&self) -> Vec<String>;
}

pub struct Hyprctl;

fn run_hyprctl(args: &[&str]) -> Result<String, String> {
    let output = Command::new("hyprctl")
        .args(args)
        .output()
        .map_err(|error| error.to_string())?;
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

impl Compositor for Hyprctl {
    fn apply(&self, provider: Provider, lines: &[String]) -> Result<(), String> {
        for line in lines {
            // Exit code is always 0, the reply text decides / El código siempre es 0, decide el texto
            let reply = match provider {
                Provider::Lua => run_hyprctl(&["eval", line])?,
                Provider::Hyprlang => {
                    let (key, value) = line.split_once('=').ok_or_else(|| line.clone())?;
                    run_hyprctl(&["keyword", key.trim(), value.trim()])?
                }
            };
            if reply != "ok" {
                return Err(reply);
            }
        }
        Ok(())
    }

    fn reload(&self, reload: Reload) {
        let args: &[&str] = match reload {
            Reload::WithMonitors => &["reload"],
            Reload::ConfigOnly => &["reload", "config-only"],
        };
        let _ = Command::new("hyprctl")
            .args(args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }

    fn errors(&self) -> Vec<String> {
        run_hyprctl(&["configerrors", "-j"])
            .ok()
            .and_then(|json| serde_json::from_str::<Vec<String>>(&json).ok())
            .unwrap_or_default()
            .into_iter()
            .filter(|error| !error.trim().is_empty())
            .collect()
    }
}

pub fn float_option(name: &str) -> Option<f64> {
    let text = run_hyprctl(&["getoption", name, "-j"]).ok()?;
    serde_json::from_str::<serde_json::Value>(&text).ok()?["float"].as_f64()
}

pub fn bool_option(name: &str) -> Option<bool> {
    let text = run_hyprctl(&["getoption", name, "-j"]).ok()?;
    serde_json::from_str::<serde_json::Value>(&text).ok()?["bool"].as_bool()
}

// Gaps come as "top right bottom left", the first is used / Los espacios vienen como "arriba derecha abajo izquierda", se usa el primero
pub fn gap_option(name: &str) -> Option<i64> {
    let text = run_hyprctl(&["getoption", name, "-j"]).ok()?;
    let option = serde_json::from_str::<serde_json::Value>(&text).ok()?;
    option["css"]
        .as_str()?
        .split_whitespace()
        .next()?
        .parse()
        .ok()
        .or_else(|| option["int"].as_i64())
}

// First gradient color as 6 hex digits / Primer color del degradado en 6 dígitos hex
pub fn color_option(name: &str) -> Option<String> {
    let text = run_hyprctl(&["getoption", name, "-j"]).ok()?;
    let option = serde_json::from_str::<serde_json::Value>(&text).ok()?;
    first_gradient_color(option["gradient"].as_str()?)
}

fn first_gradient_color(gradient: &str) -> Option<String> {
    let argb = gradient.split_whitespace().next()?;
    (argb.len() == 8 && argb.chars().all(|c| c.is_ascii_hexdigit())).then(|| argb[2..].to_lowercase())
}

pub fn int_option(name: &str) -> Option<i64> {
    let text = run_hyprctl(&["getoption", name, "-j"]).ok()?;
    serde_json::from_str::<serde_json::Value>(&text).ok()?["int"].as_i64()
}

pub fn workspace_one_monitor() -> Option<String> {
    let text = run_hyprctl(&["workspacerules", "-j"]).ok()?;
    let rules: Vec<serde_json::Value> = serde_json::from_str(&text).ok()?;
    rules
        .iter()
        .rev()
        .find(|rule| rule["workspaceString"].as_str() == Some("1"))
        .and_then(|rule| rule["monitor"].as_str())
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_gradient_color_drops_the_alpha() {
        assert_eq!(
            first_gradient_color("ffffffff ff2b3442 45deg").as_deref(),
            Some("ffffff")
        );
        assert_eq!(first_gradient_color("ee33ccff 45deg").as_deref(), Some("33ccff"));
        assert_eq!(first_gradient_color("45deg"), None);
    }
}
