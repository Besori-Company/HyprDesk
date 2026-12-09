// Live tests against a nested Hyprland, run by hand only.
// Tests en vivo contra un Hyprland anidado, solo a mano.
//
// HYPRDESK_LIVE_HOME=<home> HOME=<home> XDG_RUNTIME_DIR=<rt> HYPRLAND_INSTANCE_SIGNATURE=<sig> \
//   cargo test live_ -- --ignored --nocapture --test-threads=1

use super::hyprctl::Compositor;
use super::migration;
use super::provider::Provider;
use crate::backend::common::autostart;
use crate::backend::features::{monitors, opacity};
use crate::config::{Config, hypr_dir};
use std::fs;
use std::process::Command;
use std::time::Duration;

// Only runs in a test home, never a real session / Solo corre en un home de prueba, nunca en una sesión real
fn guard() -> bool {
    std::env::var("HYPRDESK_LIVE_HOME")
        .ok()
        .is_some_and(|h| Some(h) == std::env::var("HOME").ok())
}

fn hyprctl(args: &[&str]) {
    let _ = Command::new("hyprctl").args(args).output();
}

// Lua reloads after the write / Lua recarga tras la escritura
fn settle() {
    std::thread::sleep(Duration::from_millis(700));
}

fn errors() -> Vec<String> {
    super::hyprctl::Hyprctl.errors()
}

// The file always matches the saved state / El fichero siempre coincide con el estado guardado
fn assert_file_matches_state(provider: Provider) {
    let file = fs::read_to_string(hypr_dir().join(provider.managed_file_name())).unwrap();
    assert_eq!(file, super::render::render(provider, &super::state::load_state()));
}

#[test]
#[ignore]
fn live_full_round_trip() {
    if !guard() {
        eprintln!("skipped: HYPRDESK_LIVE_HOME must equal HOME");
        return;
    }
    let provider = super::provider::detect_provider();
    println!("provider: {provider:?}");

    let report = migration::on_startup().expect("the test home carries 1.0.x leftovers");
    println!(
        "migrated {} entries, backup in {}",
        report.moved,
        report.backup.display()
    );
    assert!(migration::on_startup().is_none());
    settle();
    let entry_path = hypr_dir().join(provider.main_file_name());
    assert!(super::config_file::has_include(
        provider,
        &fs::read_to_string(&entry_path).unwrap()
    ));
    assert_file_matches_state(provider);
    assert!(errors().is_empty(), "{:?}", errors());

    autostart::setup_autostart(&Config::default());
    assert!(super::state::load_state().autostart.is_some());
    assert_file_matches_state(provider);

    opacity::set_opacity(crate::backend::common::WindowState::Active, 0.8).unwrap();
    settle();
    assert_eq!(super::hyprctl::float_option("decoration:active_opacity"), Some(0.8));
    assert_eq!(super::conflicts::conflicts(), super::conflicts::Conflicts::default());

    opacity::set_app_opacity("kitty", 0.7).unwrap();
    assert!(
        opacity::saved_app_opacities()
            .iter()
            .any(|a| a.app == "kitty" && a.active == 0.7)
    );
    opacity::remove_app_opacity("kitty").unwrap();
    assert!(!opacity::saved_app_opacities().iter().any(|a| a.app == "kitty"));
    assert!(opacity::set_app_opacity("bad,class", 0.5).is_err());
    assert_file_matches_state(provider);

    let mon = monitors::connected_monitors().into_iter().next().expect("a monitor");
    let mode = monitors::current_mode(&mon);
    monitors::apply_monitor_rules(vec![monitors::monitor_rule(&mon.name, &mode, (0, 0), 1.0, 0, None)]).unwrap();
    settle();
    let now = monitors::connected_monitors()
        .into_iter()
        .find(|m| m.name == mon.name)
        .unwrap();
    assert_eq!((now.x, now.y, now.scale, now.transform), (0, 0, 1.0, 0));

    monitors::set_primary_monitor(&mon.name).unwrap();
    settle();
    assert_eq!(monitors::primary_monitor_name().as_deref(), Some(mon.name.as_str()));

    // A value set after the include shows up as overridden / Un valor puesto tras el include aparece como pisado
    let original = fs::read_to_string(&entry_path).unwrap();
    let late = match provider {
        Provider::Hyprlang => "decoration:active_opacity = 0.5",
        Provider::Lua => "hl.config({ decoration = { active_opacity = 0.5 } })",
    };
    fs::write(&entry_path, format!("{original}{late}\n")).unwrap();
    hyprctl(&["reload", "config-only"]);
    settle();
    assert!(super::conflicts::conflicts().opacity_active);
    fs::write(&entry_path, &original).unwrap();
    hyprctl(&["reload", "config-only"]);
    settle();
    assert!(!super::conflicts::conflicts().opacity_active);

    // Even with a bad mode, file and state match / Incluso con un modo inválido, fichero y estado coinciden
    let before = super::state::load_state();
    let bad = monitors::apply_monitor_rules(vec![monitors::monitor_rule(&mon.name, "notamode", (0, 0), 1.0, 0, None)]);
    println!("bad mode: {bad:?}");
    if bad.is_err() {
        assert_eq!(super::state::load_state(), before);
    }
    assert_file_matches_state(provider);

    monitors::apply_monitor_rules(vec![monitors::monitor_rule(&mon.name, &mode, (0, 0), 1.0, 0, None)]).unwrap();
    settle();
    assert!(
        errors().iter().all(|e| !e.contains(provider.managed_file_name())),
        "{:?}",
        errors()
    );
    println!(
        "final file:\n{}",
        fs::read_to_string(hypr_dir().join(provider.managed_file_name())).unwrap()
    );
}
