<p align="right"><a href="docs/README.es.md">Español</a></p>

<p align="center">
  <img src="docs/screenshots/Banner.png" width="595" alt="HyprDesk">
</p>

<p align="center">
  <strong>HyprDesk by Besori</strong> is a native control center for <a href="https://hyprland.org">Hyprland</a>, written in Rust.<br>
  Adjust brightness, night mode, monitors, window opacity, appearance and your user profile without editing config files.
</p>

<p align="center">
  <a href="https://en.besoricompany.com/pages/hyprdesk.html">besoricompany.com</a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-2024-3577B1?style=flat-square&color=3577B1"/>
  <img src="https://img.shields.io/badge/iced-0.14-3577B1?style=flat-square&color=3577B1"/>
  <img src="https://img.shields.io/badge/Hyprland-3577B1?style=flat-square&color=3577B1"/>
  <img src="https://img.shields.io/badge/License-GPL--3.0-3577B1?style=flat-square&color=3577B1"/>
</p>

---

## <img src="docs/icons/grid.svg" width="32" align="absmiddle" alt=""> Features

### Brightness
Control your screen brightness in real time. Automatically detects the best available method (`brightnessctl` or gamma fallback), and can restore the last value on every boot via `exec-once`.

### Night mode
Reduce eye strain at night by lowering the color temperature (1000–6500 K). Works with nothing else installed, using HyprDesk's own night daemon. If you have `hyprsunset` it is used instead, and `wlsunset` is the fallback.

### Monitors
Full monitor management from a single panel:
- **Drag-to-arrange** canvas, move monitors visually, positions snap to edges automatically
- Resolution & refresh rate selector
- Position (X / Y), orientation and scale per monitor
- Set any monitor as primary (assigns workspace 1)

### Opacity
Fine-tune window transparency without editing your own config files:
- Global opacity for active and inactive windows
- Per-app overrides, pick from open windows or type a class manually

### Appearance
Change how your desktop looks, with a live window preview:
- System-wide light / dark theme for GTK and Qt
- Border size, corner rounding and gaps between windows
- Active and inactive border colors, as a single color or a gradient of up to 4 colors with any angle
- Wallpaper colors with `wallust`: borders follow your wallpaper's palette, mixed with fixed colors if you like
- Blur, shadows and dimming of inactive windows

### Profile
Personalise your desktop environment:
- Change your avatar with a built-in crop tool
- Edit your display name
- Switch app language (English / Spanish)
- Change the system locale

---

## <img src="docs/icons/image.svg" width="32" align="absmiddle" alt=""> Screenshots

### Brightness & night mode
![Brightness & night mode](docs/screenshots/en/brightness.png)

### Monitors
![Monitors](docs/screenshots/en/monitors.png)

### Opacity
![Opacity](docs/screenshots/en/opacity.png)

### Appearance
![Appearance](docs/screenshots/en/appearance.png)

### Profile
![Profile](docs/screenshots/en/profile.png)

---

## <img src="docs/icons/download.svg" width="32" align="absmiddle" alt=""> Installation

### Quick install (all distros)

```bash
curl -fsSL https://raw.githubusercontent.com/Besori-Company/HyprDesk/main/scripts/install.sh | bash
```

Downloads the latest precompiled binary and sets everything up. No Rust required.

---

### Arch / Manjaro (AUR)

> **Coming soon** — the package is not on the AUR yet. Use the quick install above in the meantime.

```bash
yay -S hyprdesk
# or
paru -S hyprdesk
```

---

### Debian / Ubuntu

```bash
curl -LO https://github.com/Besori-Company/HyprDesk/releases/latest/download/hyprdesk_amd64.deb
sudo dpkg -i hyprdesk_amd64.deb
```

---

### Fedora (Copr)

```bash
sudo dnf copr enable besori/hyprdesk
sudo dnf install hyprdesk
```

Updates arrive with `sudo dnf upgrade`.

---

### Fedora / RHEL (.rpm)

```bash
sudo dnf install https://github.com/Besori-Company/HyprDesk/releases/latest/download/hyprdesk_x86_64.rpm
```

---

### Build from source

```bash
git clone https://github.com/Besori-Company/HyprDesk.git
cd HyprDesk
./scripts/install.sh
```

Requires a Rust toolchain (`rustup`) and a GPU with Vulkan support.

---

**Required tools** (installed automatically by the installer):
- `brightnessctl`: Hardware backlight control
- `hyprsunset` / `wlsunset`: Night mode. On any distro, hyprsunset is used when installed, otherwise HyprDesk's own daemon, with wlsunset as fallback. If none is found the installer adds one just in case, hyprsunset where your distro has it and wlsunset otherwise
- `hyprctl`: Monitor and opacity management (included with Hyprland)
- `polkit` (`pkexec`): Privilege escalation for profile settings (display name and locale)
- `glib2` (`gdbus`): AccountsService D-Bus for avatar and display name
- `accountsservice`: System daemon for user account management (avatar and display name)

## <img src="docs/icons/trash.svg" width="32" align="absmiddle" alt=""> Uninstall

```bash
curl -fsSL https://raw.githubusercontent.com/Besori-Company/HyprDesk/main/scripts/uninstall.sh | bash
```

Or if you have the repo cloned: `./scripts/uninstall.sh`

---

## <img src="docs/icons/check.svg" width="32" align="absmiddle" alt=""> Compatibility

Tested on Fedora Linux 44 and Ubuntu 26.04 with Hyprland 0.56.2, with both `hyprland.conf` and `hyprland.lua` configs. Settings are applied live via `hyprctl` and saved to HyprDesk's own file, `~/.config/hypr/hyprdesk.conf` (or `hyprdesk.lua`), loaded by one line at the end of your config. Your own files are not rewritten (only once, with a backup, to move over what older versions wrote), and a change Hyprland rejects is rolled back automatically.

---

## <img src="docs/icons/file.svg" width="32" align="absmiddle" alt=""> License

Copyright (C) 2026 Besori Company. HyprDesk is free software under the [GNU General Public License v3.0](LICENSE) (GPL-3.0-only), with no warranty.

**Attribution.** Under sections 7(b) and 7(c) of the GPL, anyone who distributes HyprDesk, modified or not, must keep the copyright notices and this author attribution, in the README and in any legal notices the program displays:

> Based on [HyprDesk by Besori Company](https://github.com/Besori-Company/HyprDesk)

Modified versions must also be clearly marked as different from the original.

**Name and logo.** The license covers the code, not the brand. Under section 7(e) of the GPL, no permission is given to use the name "HyprDesk by Besori", the Besori name or their logos as trademarks, beyond the attribution above. Modified versions should use a different name and logo.

The Nunito font is distributed under the [SIL Open Font License 1.1](assets/fonts/OFL.txt). Icons from Feather and Lucide, [MIT and ISC](assets/icons/ICONS-LICENSE.txt).
