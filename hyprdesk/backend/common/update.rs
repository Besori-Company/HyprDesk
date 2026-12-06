// Update check against the latest GitHub release.
// Comprobación de actualizaciones contra la última release de GitHub.

use std::time::Duration;

pub async fn check_latest_version() -> Option<String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .user_agent("HyprDesk")
        .build()
        .ok()?;
    let json: serde_json::Value = client
        .get("https://api.github.com/repos/Besori-Company/HyprDesk/releases/latest")
        .send()
        .await
        .ok()?
        .json()
        .await
        .ok()?;
    let tag = json["tag_name"].as_str()?.trim_start_matches('v').to_string();
    if is_newer(&tag) { Some(tag) } else { None }
}

fn is_newer(latest: &str) -> bool {
    parse_version(latest) > parse_version(env!("CARGO_PKG_VERSION"))
}

// "1.2.3" -> (1, 2, 3)
fn parse_version(version: &str) -> (u32, u32, u32) {
    let mut numbers = version.split('.').filter_map(|part| part.parse().ok());
    (
        numbers.next().unwrap_or(0),
        numbers.next().unwrap_or(0),
        numbers.next().unwrap_or(0),
    )
}

pub fn open_releases_page() {
    let _ = std::process::Command::new("xdg-open")
        .arg("https://github.com/Besori-Company/HyprDesk/releases")
        .spawn();
}
