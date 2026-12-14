// Brightness page backend: backlight with brightnessctl, or gamma when there is none; plus night light.
// Backend de la página de brillo: retroiluminación con brightnessctl, o gamma si no la hay; y luz nocturna.

pub mod gamma_daemon;
pub mod night_light;

use crate::backend::common::system::{file_name, run_command};
use crate::config::Config;
use night_light::NEUTRAL_TEMP_K;

pub fn has_backlight() -> bool {
    let (exit_code, devices) = run_command(&["brightnessctl", "-l"]);
    exit_code == 0 && devices.to_lowercase().contains("backlight")
}

pub fn current_brightness(config: &Config) -> u32 {
    if has_backlight() {
        let (_, current) = run_command(&["brightnessctl", "get"]);
        let (_, maximum) = run_command(&["brightnessctl", "max"]);
        if let (Ok(current), Ok(maximum @ 1..)) = (current.parse::<u64>(), maximum.parse::<u64>()) {
            return (current * 100 / maximum).clamp(1, 100) as u32;
        }
    }
    config.brightness
}

pub fn backlight_percent() -> Option<u32> {
    let device = std::fs::read_dir("/sys/class/backlight").ok()?.flatten().next()?.path();
    let read = |name: &str| {
        std::fs::read_to_string(device.join(name))
            .ok()?
            .trim()
            .parse::<u64>()
            .ok()
    };
    let (current, maximum) = (read("brightness")?, read("max_brightness")?);
    (maximum > 0).then(|| ((current * 100 + maximum / 2) / maximum).clamp(1, 100) as u32)
}

pub fn set_brightness(percent: u32, config: &Config) {
    let percent = percent.clamp(10, 100);
    if has_backlight() {
        run_command(&["brightnessctl", "set", &format!("{percent}%")]);
        return;
    }
    let temperature = if config.night_mode {
        config.night_temp
    } else {
        NEUTRAL_TEMP_K
    };
    night_light::queue_gamma(percent, temperature);
}

// Label for the UI and whether brightness can be changed at all / Texto para la UI y si se puede cambiar el brillo
pub fn brightness_method() -> (&'static str, bool) {
    if has_backlight() {
        return ("backlight (brightnessctl)", true);
    }
    if let Some(tool) = night_light::gamma_tool() {
        let label = format!("gamma ({})", file_name(&tool));
        return (Box::leak(label.into_boxed_str()), true);
    }
    ("no tool installed", false)
}
