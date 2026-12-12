<p align="right"><a href="docs/CHANGELOG.es.md">Español</a></p>

# Changelog

## 1.1.3

HyprDesk is now free software under the GPL-3.0 license.

- Modified versions that are distributed must keep the attribution to Besori.
- The font and icon licenses are now included.

## 1.1.2

Monitors can now be mirrored.

- New Copr package for Fedora that updates along with the rest of the system.
- The sidebar looks the same on every graphics card.

## 1.1.1

HyprDesk is published on crates.io and can be installed with `cargo install hyprdesk`.

## 1.1.0

New Appearance page with live preview.

- Light or dark theme for GTK and Qt apps.
- Border width, corner rounding and gaps between windows.
- Solid borders or gradients of up to 4 colors.
- Borders with your wallpaper colors, using wallust or pywal.
- Blur, shadows and dimming of inactive windows.
- Brightness and night mode now share one page.
- Dragging a monitor applies the same limits as the X and Y fields.
- New sidebar design.

## 1.0.6

Night mode no longer needs external programs.

- If hyprsunset is installed it is used instead of the built-in daemon, with wlsunset as a fallback.
- If hyprsunset is already running, HyprDesk uses that instance instead of starting another.
- The installer only adds hyprsunset or wlsunset if you have neither.
- Tested on Fedora 44 and Ubuntu 26.04 with Hyprland 0.56.2.

## 1.0.5

Works with hyprland.lua.

- HyprDesk saves its settings to `~/.config/hypr/hyprdesk.conf` or `hyprdesk.lua` without touching your files.
- Settings from older versions are moved over automatically the first time, with a backup.
- If Hyprland rejects a change, it is reverted automatically.
- Warning when your config overrides a HyprDesk setting.
- Fixed night mode with wlsunset.
- New design for the update notice and the primary monitor label.

## 1.0.4

Improved monitor placement.

- Dragging is smoother and takes each monitor’s scale into account.
- Monitors can no longer overlap.
- Position fields only accept valid values.
- Dropdowns no longer close on their own when the screen refreshes.
- The display name is validated before saving.
- Fixed the night mode temperature confirmation.
- Fixed bugs in the quick installer and in building from source.

## 1.0.3

New uninstall script.

- `scripts/uninstall.sh` also removes the system package if you installed the .deb or .rpm.
- Night mode is also restored at startup on laptops.

## 1.0.2

Brightness and night mode can be restored at login.

- New options `--version` and `--help`.
- The update notice shows the new version number.

## 1.0.1

The .deb and .rpm packages add HyprDesk to the app launcher.

## 1.0.0

First public release.

- Brightness, with brightnessctl or gamma.
- Night mode from 1000 to 6500 K.
- Drag-and-drop monitor layout with resolution, refresh rate, position, orientation, scale and primary monitor.
- Window opacity, global or per app.
- Profile with photo, name, app language and system locale.
