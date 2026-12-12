%global debug_package %{nil}

Name:           hyprdesk
Version:        1.1.3
Release:        1%{?dist}
Summary:        Control center for Hyprland

License:        GPL-3.0-only
URL:            https://en.besoricompany.com/pages/hyprdesk.html
Source0:        https://github.com/Besori-Company/HyprDesk/archive/v%{version}/HyprDesk-%{version}.tar.gz

ExclusiveArch:  x86_64 aarch64

BuildRequires:  cargo
BuildRequires:  rust
BuildRequires:  gcc

Requires:       hyprland
Requires:       which
Requires:       libxkbcommon
Requires:       vulkan-loader
Recommends:     brightnessctl
Recommends:     (hyprsunset or wlsunset)
Recommends:     polkit
Recommends:     accountsservice
Recommends:     xdg-desktop-portal
Suggests:       wallust

%description
HyprDesk by Besori is a native control center for Hyprland, written in Rust.
Adjust brightness, night mode, monitors, window opacity, appearance and your
user profile without editing config files.

%prep
%autosetup -n HyprDesk-%{version}

%build
# Needs internet in COPR / Necesita internet en COPR
cargo build --release --locked

%install
install -Dm755 target/release/hyprdesk %{buildroot}%{_bindir}/hyprdesk
install -Dm644 assets/icons/hyprdesk.png %{buildroot}%{_datadir}/pixmaps/hyprdesk.png
install -Dm644 pkg/hyprdesk.desktop %{buildroot}%{_datadir}/applications/hyprdesk.desktop

%files
%license LICENSE assets/fonts/OFL.txt assets/icons/ICONS-LICENSE.txt
%doc README.md
%{_bindir}/hyprdesk
%{_datadir}/pixmaps/hyprdesk.png
%{_datadir}/applications/hyprdesk.desktop

%changelog
* Sat Dec 12 2026 Besori Company - 1.1.3-1
- License changed to GPL-3.0-only
- Include font and icon licenses

* Wed Dec 09 2026 Besori Company - 1.1.2-1
- Mirror monitors
- Opaque sunken pill, same look on any GPU

* Tue Dec 08 2026 Besori Company - 1.1.1-1
- Initial COPR package
