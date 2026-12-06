// Applies a change: live in Hyprland, then saved to file and state, rolled back on error.
// Aplica un cambio: en vivo en Hyprland, luego al fichero y al estado, y se deshace si falla.

use super::config_file::{ensure_include, refresh_inactive_copy, write_atomic};
use super::hyprctl::{Compositor, Hyprctl, Reload};
use super::provider::{Provider, detect_provider};
use super::render::render;
use super::state::{HyprState, load_state, load_state_from, save_state_to};
use crate::config::{config_dir, hypr_dir};
use std::fs;
use std::path::Path;

// Live, then file, then check errors; on error the previous file returns /
// En vivo, luego fichero, luego errores; si falla vuelve el fichero anterior
pub fn commit(
    hypr_config_dir: &Path,
    state_dir: &Path,
    provider: Provider,
    new_state: &HyprState,
    live: &[String],
    reload: Reload,
    compositor: &dyn Compositor,
) -> Result<(), String> {
    compositor.apply(provider, live)?;

    let managed = hypr_config_dir.join(provider.managed_file_name());
    let previous = load_state_from(state_dir);
    fs::create_dir_all(hypr_config_dir).map_err(|e| e.to_string())?;
    // Write the file before the include, Lua fails on a missing module / Fichero antes que el include, Lua falla si falta el módulo
    write_atomic(&managed, &render(provider, new_state)).map_err(|e| e.to_string())?;
    ensure_include(provider, hypr_config_dir).map_err(|e| e.to_string())?;
    save_state_to(state_dir, new_state).map_err(|e| e.to_string())?;
    // Only Lua needs monitors reloaded from the file / Solo Lua necesita recargar los monitores del fichero
    let reload = if provider == Provider::Lua {
        reload
    } else {
        Reload::ConfigOnly
    };
    compositor.reload(reload);

    let our_errors: Vec<String> = compositor
        .errors()
        .into_iter()
        .filter(|e| e.contains(provider.managed_file_name()))
        .collect();
    if our_errors.is_empty() {
        let _ = refresh_inactive_copy(provider, hypr_config_dir, new_state);
        return Ok(());
    }
    let _ = write_atomic(&managed, &render(provider, &previous));
    let _ = save_state_to(state_dir, &previous);
    compositor.reload(reload);
    Err(our_errors.join("\n"))
}

// Edits the saved state and applies it / Edita el estado guardado y lo aplica
pub fn update(
    edit: impl FnOnce(&mut HyprState),
    live: impl FnOnce(Provider, &HyprState) -> Vec<String>,
    reload: Reload,
) -> Result<(), String> {
    let provider = detect_provider();
    let mut new_state = load_state();
    edit(&mut new_state);
    let lines = live(provider, &new_state);
    commit(
        &hypr_dir(),
        &config_dir(),
        provider,
        &new_state,
        &lines,
        reload,
        &Hyprctl,
    )
}

#[cfg(test)]
mod tests {
    use super::super::config_file::refresh_inactive_copy;
    use super::super::render::{INACTIVE_COPY_NOTE, primary_line, render, render_inactive_copy};
    use super::super::test_support::{FakeHyprland, sample, scratch};
    use super::*;
    use std::process::Command;

    #[test]
    fn commit_writes_file_include_and_state() {
        let home = scratch("commit");
        let hypr_config_dir = home.join(".config/hypr");
        let state_dir = home.join(".config/hyprdesk");
        fs::write(
            hypr_config_dir.join("hyprland.conf"),
            "monitor = , preferred, auto, 1\n",
        )
        .unwrap();
        let compositor = FakeHyprland::default();
        let live = vec![primary_line(Provider::Hyprlang, "HDMI-A-2")];

        commit(
            &hypr_config_dir,
            &state_dir,
            Provider::Hyprlang,
            &sample(),
            &live,
            Reload::ConfigOnly,
            &compositor,
        )
        .unwrap();
        commit(
            &hypr_config_dir,
            &state_dir,
            Provider::Hyprlang,
            &sample(),
            &live,
            Reload::ConfigOnly,
            &compositor,
        )
        .unwrap();

        assert_eq!(
            fs::read_to_string(hypr_config_dir.join("hyprdesk.conf")).unwrap(),
            render(Provider::Hyprlang, &sample())
        );
        let entry = fs::read_to_string(hypr_config_dir.join("hyprland.conf")).unwrap();
        assert!(entry.starts_with("monitor = , preferred, auto, 1\n"));
        assert_eq!(entry.matches("hyprdesk.conf").count(), 1, "{entry}");
        assert_eq!(load_state_from(&state_dir), sample());
        assert_eq!(compositor.applied.borrow().len(), 2);
        assert_eq!(*compositor.reloads.borrow(), 2);
    }

    // The other format's file must not run the startup script again / El fichero del otro formato no debe volver a lanzar el script de arranque
    #[test]
    fn the_file_of_the_other_format_loses_its_autostart() {
        for provider in [Provider::Lua, Provider::Hyprlang] {
            let home = scratch(&format!("inactive-copy-{provider:?}"));
            let hypr_config_dir = home.join(".config/hypr");
            let state_dir = home.join(".config/hyprdesk");
            let inactive_copy = hypr_config_dir.join(provider.opposite().managed_file_name());
            let older = HyprState {
                opacity_active: Some(0.5),
                ..sample()
            };
            fs::write(&inactive_copy, render(provider.opposite(), &older)).unwrap();
            let compositor = FakeHyprland::default();

            commit(
                &hypr_config_dir,
                &state_dir,
                provider,
                &sample(),
                &[],
                Reload::ConfigOnly,
                &compositor,
            )
            .unwrap();

            let managed = fs::read_to_string(hypr_config_dir.join(provider.managed_file_name())).unwrap();
            assert_eq!(managed.matches("hyprdesk-startup.sh").count(), 1, "{managed}");
            let text = fs::read_to_string(&inactive_copy).unwrap();
            assert!(
                !text.contains("hyprdesk-startup.sh") && !text.contains("Autostart"),
                "{text}"
            );
            // Everything else matches the saved settings / Todo lo demás coincide con los ajustes guardados
            assert_eq!(text, render_inactive_copy(provider.opposite(), &sample()));
            let no_autostart = HyprState {
                autostart: None,
                ..sample()
            };
            let settings = |s: &str| {
                s.lines()
                    .skip(1)
                    .filter(|l| !l.contains(INACTIVE_COPY_NOTE))
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            };
            assert_eq!(settings(&text), settings(&render(provider.opposite(), &no_autostart)));

            // A second pass changes nothing / Una segunda pasada no cambia nada
            let before = fs::metadata(&inactive_copy).unwrap().modified().unwrap();
            refresh_inactive_copy(provider, &hypr_config_dir, &sample()).unwrap();
            assert_eq!(fs::metadata(&inactive_copy).unwrap().modified().unwrap(), before);
        }
    }

    // If Hyprland rejects the change the other file stays as it was / Si Hyprland rechaza el cambio el otro fichero se queda como estaba
    #[test]
    fn a_rolled_back_commit_leaves_the_inactive_copy_as_it_was() {
        let home = scratch("inactive-copy-rollback");
        let hypr_config_dir = home.join(".config/hypr");
        let state_dir = home.join(".config/hyprdesk");
        let before = render(Provider::Hyprlang, &sample());
        fs::write(hypr_config_dir.join("hyprdesk.conf"), &before).unwrap();
        let compositor = FakeHyprland {
            errors: vec![format!(
                "require(\"hyprdesk\"): {}:3: boom",
                hypr_config_dir.join("hyprdesk.lua").display()
            )],
            ..Default::default()
        };

        assert!(
            commit(
                &hypr_config_dir,
                &state_dir,
                Provider::Lua,
                &sample(),
                &[],
                Reload::ConfigOnly,
                &compositor
            )
            .is_err()
        );
        assert_eq!(
            fs::read_to_string(hypr_config_dir.join("hyprdesk.conf")).unwrap(),
            before
        );
    }

    #[test]
    fn a_change_hyprland_rejects_live_is_never_saved() {
        let home = scratch("reject");
        let hypr_config_dir = home.join(".config/hypr");
        let state_dir = home.join(".config/hyprdesk");
        let compositor = FakeHyprland {
            reject: Some("error: attempt to call a nil value".into()),
            ..Default::default()
        };

        let err = commit(
            &hypr_config_dir,
            &state_dir,
            Provider::Lua,
            &sample(),
            &["x".into()],
            Reload::ConfigOnly,
            &compositor,
        )
        .unwrap_err();

        assert!(err.contains("nil value"));
        assert!(!hypr_config_dir.join("hyprdesk.lua").exists());
        assert_eq!(load_state_from(&state_dir), HyprState::default());
    }

    #[test]
    fn errors_in_our_file_roll_back_to_the_previous_one() {
        let home = scratch("rollback");
        let hypr_config_dir = home.join(".config/hypr");
        let state_dir = home.join(".config/hyprdesk");
        let good = HyprState {
            opacity_active: Some(0.9),
            ..HyprState::default()
        };
        commit(
            &hypr_config_dir,
            &state_dir,
            Provider::Lua,
            &good,
            &[],
            Reload::ConfigOnly,
            &FakeHyprland::default(),
        )
        .unwrap();

        let broken = FakeHyprland {
            errors: vec![format!(
                "require(\"hyprdesk\"): {}:3: boom",
                hypr_config_dir.join("hyprdesk.lua").display()
            )],
            ..Default::default()
        };
        let err = commit(
            &hypr_config_dir,
            &state_dir,
            Provider::Lua,
            &sample(),
            &[],
            Reload::WithMonitors,
            &broken,
        )
        .unwrap_err();

        assert!(err.contains("boom"));
        assert_eq!(
            fs::read_to_string(hypr_config_dir.join("hyprdesk.lua")).unwrap(),
            render(Provider::Lua, &good)
        );
        assert_eq!(load_state_from(&state_dir), good);
        assert_eq!(*broken.reloads.borrow(), 2);
    }

    #[test]
    fn errors_in_the_users_files_are_not_ours_to_undo() {
        let home = scratch("foreign-errors");
        let hypr_config_dir = home.join(".config/hypr");
        let state_dir = home.join(".config/hyprdesk");
        let compositor = FakeHyprland {
            errors: vec!["Config error in file /home/u/.config/hypr/UserKeybinds.conf at line 4".into()],
            ..Default::default()
        };
        commit(
            &hypr_config_dir,
            &state_dir,
            Provider::Hyprlang,
            &sample(),
            &[],
            Reload::ConfigOnly,
            &compositor,
        )
        .unwrap();
        assert_eq!(load_state_from(&state_dir), sample());
    }

    // Real Hyprland parses our files; skipped if not installed / El Hyprland real lee nuestros ficheros; se omite si no está
    #[test]
    fn hyprland_accepts_both_generated_files() {
        if Command::new("Hyprland").arg("--version").output().is_err() {
            return;
        }
        for provider in [Provider::Hyprlang, Provider::Lua] {
            let home = scratch(&format!("verify-{provider:?}"));
            let hypr_config_dir = home.join(".config/hypr");
            fs::write(hypr_config_dir.join(provider.main_file_name()), "").unwrap();
            commit(
                &hypr_config_dir,
                &home.join(".config/hyprdesk"),
                provider,
                &sample(),
                &[],
                Reload::ConfigOnly,
                &FakeHyprland::default(),
            )
            .unwrap();

            let output = Command::new("Hyprland")
                .args(["--verify-config", "--config"])
                .arg(hypr_config_dir.join(provider.main_file_name()))
                .env("HOME", &home)
                .env("XDG_CONFIG_HOME", home.join(".config"))
                .output()
                .unwrap();
            let text = String::from_utf8_lossy(&output.stdout);
            assert!(text.contains("config ok"), "{provider:?}:\n{text}");
        }
    }
}
