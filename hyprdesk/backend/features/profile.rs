// Profile: display name, avatar and system locale (AccountsService, localectl).
// Perfil: nombre visible, avatar e idioma del sistema (AccountsService, localectl).

use crate::config::config_dir;
use std::fs;
use std::path::Path;
use std::process::Command;

pub fn current_username() -> String {
    std::env::var("USER").unwrap_or_else(|_| "user".into())
}

pub fn current_display_name() -> String {
    // GECOS field of /etc/passwd / Campo GECOS de /etc/passwd
    let username = current_username();
    if let Ok(content) = fs::read_to_string("/etc/passwd") {
        for line in content.lines() {
            let fields: Vec<&str> = line.split(':').collect();
            if fields.len() >= 5 && fields[0] == username {
                let gecos = fields[4].split(',').next().unwrap_or("").trim();
                if !gecos.is_empty() {
                    return gecos.to_string();
                }
            }
        }
    }
    username
}

pub fn current_avatar_path() -> Option<String> {
    // AccountsService first / Primero AccountsService
    let username = current_username();
    let accounts_file = format!("/var/lib/AccountsService/users/{username}");
    if let Ok(content) = fs::read_to_string(&accounts_file) {
        for line in content.lines() {
            if let Some(path) = line.strip_prefix("Icon=") {
                let path = path.trim();
                if !path.is_empty() && Path::new(path).exists() {
                    return Some(path.to_string());
                }
            }
        }
    }
    // Then our own copy / Después nuestra copia
    let local = config_dir().join("avatars").join("avatar.png");
    if local.exists() {
        Some(local.to_string_lossy().into_owned())
    } else {
        None
    }
}

pub const NAME_MAX_CHARS: usize = 64;
// Characters that would break /etc/passwd / Caracteres que romperían /etc/passwd
const NAME_FORBIDDEN_CHARS: [char; 4] = [',', ':', '=', '"'];

pub fn sanitize_display_name(name: &str) -> String {
    name.chars()
        .filter(|c| !NAME_FORBIDDEN_CHARS.contains(c) && !c.is_control())
        .take(NAME_MAX_CHARS)
        .collect()
}

pub fn set_display_name(name: &str) -> bool {
    let uid = current_uid();
    let object_path = format!("/org/freedesktop/Accounts/User{uid}");
    let quoted = format!("\"{}\"", name.replace('\\', "\\\\").replace('"', "\\\""));
    let result = Command::new("gdbus")
        .args([
            "call",
            "--system",
            "--dest",
            "org.freedesktop.Accounts",
            "--object-path",
            &object_path,
            "--method",
            "org.freedesktop.Accounts.User.SetRealName",
            &quoted,
        ])
        .output();
    if result.map(|o| o.status.success()).unwrap_or(false) {
        return true;
    }
    // Fallback: pkexec chfn / Alternativa: pkexec chfn
    Command::new("pkexec")
        .args(["chfn", "-f", name, &current_username()])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

// Center and radius are fractions of the image (0..1) / Centro y radio son fracciones de la imagen (0..1)
pub fn save_cropped_avatar(source: &Path, center_x: f32, center_y: f32, radius: f32) -> Option<String> {
    let data = fs::read(source).ok()?;
    let image = ::image::load_from_memory(&data).ok()?;
    let (width, height) = (image.width(), image.height());

    let center_x = (center_x * width as f32).clamp(0.0, width as f32);
    let center_y = (center_y * height as f32).clamp(0.0, height as f32);
    let radius = (radius * width.min(height) as f32).max(1.0);

    let side = (2.0 * radius) as u32;
    let left = (center_x - radius).max(0.0).min((width.saturating_sub(side)) as f32) as u32;
    let top = (center_y - radius).max(0.0).min((height.saturating_sub(side)) as f32) as u32;
    let crop_width = side.min(width - left);
    let crop_height = side.min(height - top);

    let rgba = image.to_rgba8();
    let cropped: ::image::DynamicImage = ::image::imageops::crop_imm(&rgba, left, top, crop_width, crop_height)
        .to_image()
        .into();
    let resized = cropped.resize_to_fill(256, 256, ::image::imageops::FilterType::Lanczos3);

    let avatars_dir = config_dir().join("avatars");
    let _ = fs::create_dir_all(&avatars_dir);
    let destination = avatars_dir.join("avatar.png");
    resized.save_with_format(&destination, ::image::ImageFormat::Png).ok()?;

    let destination = destination.to_string_lossy().into_owned();
    let object_path = format!("/org/freedesktop/Accounts/User{}", current_uid());
    let _ = Command::new("gdbus")
        .args([
            "call",
            "--system",
            "--dest",
            "org.freedesktop.Accounts",
            "--object-path",
            &object_path,
            "--method",
            "org.freedesktop.Accounts.User.SetIconFile",
            &format!("\"{destination}\""),
        ])
        .output();
    Some(destination)
}

pub fn available_locales() -> Vec<String> {
    let Ok(output) = Command::new("localectl").arg("list-locales").output() else {
        return Vec::new();
    };
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty())
        .collect()
}

pub fn current_system_locale() -> String {
    if let Ok(output) = Command::new("localectl").arg("status").output() {
        for line in String::from_utf8_lossy(&output.stdout).lines() {
            if let Some(lang) = line.split("LANG=").nth(1) {
                return lang.trim().to_string();
            }
        }
    }
    std::env::var("LANG").unwrap_or_default()
}

pub fn set_system_locale(locale: &str) -> bool {
    Command::new("pkexec")
        .args(["localectl", "set-locale", &format!("LANG={locale}")])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn current_uid() -> u32 {
    std::process::Command::new("id")
        .arg("-u")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(1000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gecos_separators_are_dropped() {
        assert_eq!(sanitize_display_name("Ana, Maria"), "Ana Maria");
        assert_eq!(sanitize_display_name("root:x=0"), "rootx0");
        assert_eq!(sanitize_display_name("Ana \"la jefa\""), "Ana la jefa");
    }

    #[test]
    fn control_characters_cannot_forge_a_passwd_line() {
        assert_eq!(sanitize_display_name("Ana\nroot::0:0"), "Anaroot00");
        assert_eq!(sanitize_display_name("Ana\tLopez"), "AnaLopez");
    }

    #[test]
    fn accents_and_spaces_survive() {
        assert_eq!(
            sanitize_display_name("Ainhoa Gracía Rodríguez"),
            "Ainhoa Gracía Rodríguez"
        );
    }

    #[test]
    fn a_long_name_is_cut_to_the_limit() {
        let long = "a".repeat(NAME_MAX_CHARS + 20);
        assert_eq!(sanitize_display_name(&long).chars().count(), NAME_MAX_CHARS);
        assert!(sanitize_display_name(&"🙂".repeat(100)).len() <= 256);
    }
}
