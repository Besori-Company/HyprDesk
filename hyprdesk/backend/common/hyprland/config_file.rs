// Files in ~/.config/hypr: our own file, the include line and atomic writes.
// Ficheros en ~/.config/hypr: nuestro fichero, la línea include y escrituras atómicas.

use super::provider::Provider;
use super::render::{GENERATED_HEADER, render_inactive_copy};
use super::state::HyprState;
use std::fs;
use std::io;
use std::path::Path;

const INCLUDE_MARK: &str = "HyprDesk — keep this last / déjalo al final";

// Write to a temp file and rename; follows symlinks / Escribe a un temporal y renombra; sigue los symlinks
pub fn write_atomic(path: &Path, content: &str) -> io::Result<()> {
    let target = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let name = target.file_name().and_then(|name| name.to_str()).unwrap_or("file");
    let temporary = target.with_file_name(format!(".{name}.hyprdesk-tmp"));
    fs::write(&temporary, content)?;
    fs::rename(&temporary, &target)
}

fn include_block(provider: Provider, hypr_config_dir: &Path) -> String {
    match provider {
        Provider::Hyprlang => format!(
            "# {INCLUDE_MARK}\nsource = {}\n",
            hypr_config_dir.join(provider.managed_file_name()).display()
        ),
        Provider::Lua => format!("-- {INCLUDE_MARK}\npcall(require, \"hyprdesk\")\n"),
    }
}

pub fn has_include(provider: Provider, content: &str) -> bool {
    content
        .lines()
        .map(str::trim)
        .filter(|line| !line.starts_with(provider.comment_prefix()))
        .any(|line| match provider {
            Provider::Hyprlang => line.starts_with("source") && line.contains(provider.managed_file_name()),
            Provider::Lua => line.contains("require") && (line.contains("\"hyprdesk\"") || line.contains("'hyprdesk'")),
        })
}

// Adds the include once, at the end so our values win / Añade el include una vez, al final para que ganen nuestros valores
pub fn ensure_include(provider: Provider, hypr_config_dir: &Path) -> io::Result<()> {
    let entry = hypr_config_dir.join(provider.main_file_name());
    let content = match fs::read_to_string(&entry) {
        Ok(content) => content,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    if has_include(provider, &content) {
        return Ok(());
    }
    write_atomic(
        &entry,
        &format!("{}\n\n{}", content.trim_end(), include_block(provider, hypr_config_dir)),
    )
}

// The unused format keeps its file but loses the autostart / El formato que no se usa conserva su fichero pero pierde el autostart
pub fn refresh_inactive_copy(provider: Provider, hypr_config_dir: &Path, state: &HyprState) -> io::Result<()> {
    let other = provider.opposite();
    let inactive_copy = hypr_config_dir.join(other.managed_file_name());
    let current = match fs::read_to_string(&inactive_copy) {
        Ok(content) => content,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    // Only files HyprDesk wrote / Solo ficheros que escribió HyprDesk
    if !current.starts_with(&format!("{} {GENERATED_HEADER}", other.comment_prefix())) {
        return Ok(());
    }
    let wanted = render_inactive_copy(other, state);
    if current == wanted {
        return Ok(());
    }
    write_atomic(&inactive_copy, &wanted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::common::hyprland::test_support::{sample, scratch};

    #[test]
    fn include_is_added_once_and_comments_do_not_count() {
        for provider in [Provider::Hyprlang, Provider::Lua] {
            let home = scratch(&format!("hook-{provider:?}"));
            let hypr_config_dir = home.join(".config/hypr");
            let entry = hypr_config_dir.join(provider.main_file_name());
            let commented = format!(
                "{} source = {}\n{} pcall(require, \"hyprdesk\")\n",
                provider.comment_prefix(),
                hypr_config_dir.join("hyprdesk.conf").display(),
                provider.comment_prefix()
            );
            fs::write(&entry, format!("user line\n{commented}")).unwrap();

            ensure_include(provider, &hypr_config_dir).unwrap();
            ensure_include(provider, &hypr_config_dir).unwrap();

            let text = fs::read_to_string(&entry).unwrap();
            assert!(text.starts_with("user line\n"), "{text}");
            assert_eq!(text.matches(INCLUDE_MARK).count(), 1, "{text}");
            assert!(
                text.trim_end()
                    .ends_with(include_block(provider, &hypr_config_dir).trim_end()),
                "{text}"
            );
        }
    }

    #[test]
    fn a_missing_entry_file_is_not_created() {
        let home = scratch("no-entry");
        let hypr_config_dir = home.join(".config/hypr");
        ensure_include(Provider::Lua, &hypr_config_dir).unwrap();
        assert!(!hypr_config_dir.join("hyprland.lua").exists());
    }

    #[test]
    fn an_inactive_copy_hyprdesk_did_not_write_is_left_alone() {
        let home = scratch("inactive-copy-foreign");
        let hypr_config_dir = home.join(".config/hypr");
        let theirs = "exec-once = /home/u/.config/hypr/hyprdesk-startup.sh\n";
        fs::write(hypr_config_dir.join("hyprdesk.conf"), theirs).unwrap();

        refresh_inactive_copy(Provider::Lua, &hypr_config_dir, &sample()).unwrap();
        assert_eq!(
            fs::read_to_string(hypr_config_dir.join("hyprdesk.conf")).unwrap(),
            theirs
        );

        // It never creates a file that was not there / Nunca crea un fichero que no estaba
        refresh_inactive_copy(Provider::Hyprlang, &hypr_config_dir, &sample()).unwrap();
        assert!(!hypr_config_dir.join("hyprdesk.lua").exists());
    }

    #[test]
    fn a_symlinked_entry_keeps_its_link() {
        let home = scratch("symlink");
        let hypr_config_dir = home.join(".config/hypr");
        let real = home.join("dotfiles-hyprland.conf");
        fs::write(&real, "exec-once = waybar\n").unwrap();
        std::os::unix::fs::symlink(&real, hypr_config_dir.join("hyprland.conf")).unwrap();

        ensure_include(Provider::Hyprlang, &hypr_config_dir).unwrap();

        assert!(
            fs::symlink_metadata(hypr_config_dir.join("hyprland.conf"))
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(fs::read_to_string(&real).unwrap().contains("hyprdesk.conf"));
    }
}
