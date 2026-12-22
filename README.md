# OnOffScreens

**English** · [Español](README.es.md) · [Changelog](CHANGELOG.md)

[![Version](https://img.shields.io/badge/version-3.0.0-38e1b0)](https://github.com/pabeernosmatao/OnOffScreens/releases)
[![License](https://img.shields.io/badge/license-MIT-4aabff)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Linux%20x86__64-8ea3b9)](#requirements)
[![Tauri](https://img.shields.io/badge/Tauri-2-24c8db)](https://tauri.app)
[![KDE Plasma](https://img.shields.io/badge/KDE%20Plasma-5.27%2B%20%2F%206.x-1d99f3)](https://kde.org/plasma-desktop/)
[![Hyprland](https://img.shields.io/badge/Hyprland-0.57%2B-58e1c7)](https://hypr.land/)

> **Personal project — tested on KDE Plasma 6 (Wayland) with four screens and
> on Hyprland 0.57 (Wayland, Lua config with DMS).** The tray was verified on
> both KDE Plasma and DMS. Bug reports and patches are welcome.

**Monitor profiles for KDE Plasma and Hyprland, from the window or the system tray.**

OnOffScreens is a small **Rust + Tauri 2** application distributed as an
**AppImage**. It detects your monitors, shows their real layout, and turns them on
or off in groups ("profiles") so you can switch between the profiles you have
created with one click — without unplugging cables.

![OnOffScreens main window](docs/onoffscreens-ventana.png)

*Profiles tab: detected screens, saved profiles and the active one highlighted.*

---

## What's new in 3.0

- **Hyprland support** alongside KDE Plasma. The desktop is detected at runtime
  (and can be forced with `ONOFFSCREENS_BACKEND=kde` or
  `ONOFFSCREENS_BACKEND=hyprland`), so the same AppImage works on both desktops.
- **Live Hyprland rules without editing config files.** OnOffScreens uses
  `hl.monitor` on Hyprland 0.57+ with the Lua config API, or
  `hyprctl keyword monitor` with the classic Hyprlang parser. It works with any
  shell or config layout (including DMS) and never overwrites generated files.
- **Stable profiles and monitor settings on Hyprland.** Profiles use the MD5 hash
  of the monitor EDID and unambiguous `desc:` selectors. The current mode, scale,
  rotation, VRR, bit depth and color/SDR settings of each output are saved
  automatically in `~/.local/state/onoffscreens/hyprland.json` and restored when
  the output is enabled again.
- **Autostart that survives startup reloads.** At login OnOffScreens reapplies the
  last profile and then watches Hyprland's event socket for about 30 seconds,
  reapplying after config reloads (with a short debounce) so shells such as DMS
  regenerating their layout do not wipe the restored setup.
- **Native tray menu that opens on left or right click.** The tray is implemented
  directly on StatusNotifierItem and advertises `ItemIsMenu = true`; no
  `libayatana-appindicator` library is required. Verified on KDE Plasma and DMS.
- **Desktop-aware display settings:** KDE opens Plasma's display settings;
  Hyprland opens `nwg-displays` if installed, otherwise the active Hyprland config
  file.
- **KDE Plasma behavior preserved**, while the interface, notifications, tray and
  CLI now show the detected desktop and include specific Hyprland texts in
  Spanish, Catalan and English.

## What the AppImage does

- **Detects the desktop at runtime** and talks to KDE's KScreen
  (`kscreen-doctor`) or Hyprland (`hyprctl`).
- **Detects connected screens** and their real position and size, and draws a
  numbered map so you can tell which monitor is which at a glance.
- **Stores profiles by a stable monitor ID** (UUID on KDE, EDID hash on
  Hyprland), not by port or name, so a profile keeps working if you move a cable
  or reinstall the system.
- **Turns screens on and off by profile.** Screens that are not selected are
  disabled and the remaining ones are re-packed without gaps, preserving rows.
- **Window, native system tray and CLI** for the same profiles. Clicking the tray
  icon with the left or right mouse button opens the menu, which marks the last
  applied profile and can apply any other.
- **Autostart with the session**, starting hidden in the tray if you want. On
  Hyprland it restores the last profile after login, including across the config
  reloads that shells perform while the session starts.
- **Reconfigure displays** recovery action for when the compositor comes up with
  wrong colors or an odd picture after login.
- **Desktop-aware display settings:** Plasma's KScreen settings on KDE,
  `nwg-displays` or the active Hyprland config on Hyprland.
- **Spanish, Catalan and English**, automatic or selectable.
- **Single-file AppImage:** no installation and no root. Profiles and settings
  stay in your home directory.
- **No telemetry, no accounts, no network access.**

> OnOffScreens does **not** provide controls for resolution, refresh rate, scale,
> rotation or HDR. It only enables/disables outputs and moves them. On KDE,
> Plasma keeps your display settings. On Hyprland, the current settings of each
> monitor (mode, scale, rotation, VRR, bit depth and color settings) are saved
> automatically so a disabled screen is re-enabled the same way.

## Supported desktops

OnOffScreens detects the active session automatically (`XDG_CURRENT_DESKTOP`,
`HYPRLAND_INSTANCE_SIGNATURE`, `KDE_FULL_SESSION`, `DESKTOP_SESSION` and the
available tools). You can force a backend with `ONOFFSCREENS_BACKEND=kde` or
`ONOFFSCREENS_BACKEND=hyprland`.

- **KDE Plasma 5.27+ or 6.x** (Wayland or X11) with `kscreen-doctor` from the
  `kscreen` package.
- **Hyprland** with `hyprctl` (both the classic Hyprlang parser and the Lua config
  API in Hyprland 0.57+). Rules are applied live through Hyprland's IPC instead of
  editing a config file, so they work with any shell or config layout — including
  DMS or other setups that keep their Lua config outside `~/.config/hypr`.
  Profiles use EDID-based IDs and `desc:` monitor selectors when they are
  unambiguous, so they survive changing ports. Monitor settings are snapshotted
  automatically and restored when an output is switched back on.

On GNOME, XFCE, sway, niri and similar desktops the window opens, but there is no
display backend: it cannot detect or apply profiles. It is not available for
Windows or macOS.

The tray icon is a native **StatusNotifierItem** (the tray stack is built into the
application; no AppIndicator library is needed) and advertises `ItemIsMenu = true`,
so compatible hosts open the same menu with the left or right mouse button. Plasma
supports it natively; on Hyprland you need a StatusNotifierItem-compatible tray
(DMS works out of the box; Waybar or another shell panel with tray support also
works). On other desktops you need a compatible tray (for example GNOME with the
AppIndicator extension).

## Screenshots

### Create and edit profiles

![New profile](docs/onoffscreens-perfiles.png)

*Choose the screens to turn on by clicking the map or the list.*

### Options

![Options](docs/onoffscreens-opciones.png)

*Autostart, tray, language, reconfigure displays and advanced actions.*

### System tray

<img src="docs/onoffscreens-iconos.png" alt="OnOffScreens tray menu" width="300">

*The tray keeps every profile one click away, including the recovery action.*

## Download and run

Download the latest AppImage from
[Releases](https://github.com/pabeernosmatao/OnOffScreens/releases/latest), make it
executable and run it:

```bash
chmod +x OnOffScreens_3.0.0_amd64-full.AppImage
./OnOffScreens_3.0.0_amd64-full.AppImage
```

Two builds are published, both **x86_64**:

| Build | Size | Libraries | Recommended for |
|---|---|---|---|
| `OnOffScreens_3.0.0_amd64-full.AppImage` | ~100 MB | Bundles GTK and WebKitGTK; built-in tray | Any distro; the safe choice |
| `OnOffScreens_3.0.0_amd64-portable.AppImage` | ~3.5 MB | Uses system GTK/WebKitGTK; built-in tray | Arch/CachyOS and up-to-date systems |

Official releases are built on **Ubuntu 22.04**, so they need at most **glibc
2.35**. If you build the AppImages locally on a newer distro, they may not start
on older systems.

The portable build needs `webkit2gtk-4.1` and `gtk3`:

```bash
# Arch / CachyOS
sudo pacman -S webkit2gtk-4.1 gtk3

# Ubuntu / Debian
sudo apt install libwebkit2gtk-4.1-0 libgtk-3-0

# Fedora
sudo dnf install webkit2gtk4.1 gtk3
```

If your system has no FUSE2 (Ubuntu 24.04 by default):

```bash
sudo apt install libfuse2t64
# or
./OnOffScreens_3.0.0_amd64-full.AppImage --appimage-extract-and-run
```

AppImageLauncher, Gearlever and similar tools are optional; they only integrate
the AppImage into the application menu.

Verify the download:

```bash
sha256sum -c OnOffScreens_3.0.0_amd64-full.AppImage.sha256
```

## Requirements

| What | Needed for |
|---|---|
| **KDE Plasma 5.27+ / 6.x** with `kscreen` **or Hyprland** with `hyprctl` | Detecting and applying profiles |
| Linux **x86_64**, glibc 2.35+ | Running the official AppImages |
| `webkit2gtk-4.1` and `gtk3` | Only the portable build |
| StatusNotifierItem-compatible tray | The tray icon (native in Plasma; shell panel on Hyprland, e.g. DMS) |
| `notify-send` (optional) | Desktop notifications |

No root access is required to run OnOffScreens.

## Using it

### Window

1. **Profiles** shows the detected screens, their layout and your profiles.
2. **New profile** opens the layout editor; select the screens to turn on, name
   the profile and save it.
3. Every profile has **Apply**, **Edit** and **Delete**. The active one is
   highlighted with an **Active** badge.
4. **Options** controls autostart, the tray icon, the language, reconfigure
   displays, numbering, the desktop's display settings and the configuration
   folder. Its data card shows the detected desktop and the paths in use.

Applying a profile:
- Turns on the screens in the profile.
- Turns off the connected screens that are not in it.
- Repositions the remaining screens without gaps, keeping rows.

Only the changes that are actually needed are sent to the compositor. Applying a
profile that already matches the current layout does not reconfigure the displays
again.

### System tray

Click the tray icon with the left or right mouse button to open the menu. It
uses the native StatusNotifierItem menu and is verified on KDE Plasma and DMS.
The menu contains:

- Your profiles, with the last applied one checked.
- **Open OnOffScreens**.
- **Screens and layout…**.
- **Reconfigure displays**.
- **KDE display settings…** / **Hyprland display settings…** (launches
  `nwg-displays` if installed, otherwise opens the active Hyprland config file).
- **Quit**.

If the tray icon is enabled, closing the window keeps OnOffScreens running in the
tray. Use **Quit** to exit.

### Reconfigure displays

Use **Options → Advanced → Reconfigure displays** (or the tray entry) when the
picture or the colors look wrong after logging in. It asks the compositor to
reapply the current enabled outputs (`kscreen-doctor` on KDE, `hyprctl` +
`forcerendererreload` on Hyprland). The screen may flicker for a moment; it does
not change your active profile.

This is the quickest recovery when KDE or Hyprland starts with an HDR/high-refresh
setup that did not apply correctly. If it happens on every login, lower the
refresh rate or disable HDR for those outputs in the desktop's display settings.

### Start with the session

Enable **Start with the system** in *Options*. The entry is created in
`~/.config/autostart/onoffscreens.desktop` and points at the current AppImage. If
you move the AppImage, open it once and the path is updated automatically.

With autostart and tray enabled, the app starts hidden and only the tray icon
appears. No display queries are made while it stays in the tray; the state is read
when you open the window or run an action.

On Hyprland, monitor rules applied at runtime are kept only by the running
compositor: a logout or `hyprctl reload` returns to the rules in your Hyprland
config. With autostart enabled, OnOffScreens re-applies the last applied profile
shortly after login and then watches Hyprland's event socket for about 30 seconds.
When a shell reloads the config during startup (for example DMS regenerating its
layout), OnOffScreens waits for the reload to settle and applies the profile again,
so your screens and layout survive the next session. After a manual
`hyprctl reload` later in the session, apply a profile again (or run `--apply`) to
restore it.

### CLI

```bash
./OnOffScreens_3.0.0_amd64-full.AppImage                 # open the window
./OnOffScreens_3.0.0_amd64-full.AppImage --tray          # start in the tray only
./OnOffScreens_3.0.0_amd64-full.AppImage --list          # list profiles
./OnOffScreens_3.0.0_amd64-full.AppImage --apply "Work"  # apply by name
./OnOffScreens_3.0.0_amd64-full.AppImage --apply 2       # apply by index
./OnOffScreens_3.0.0_amd64-full.AppImage --status        # detected screens
./OnOffScreens_3.0.0_amd64-full.AppImage --renumber      # recompute numbering
./OnOffScreens_3.0.0_amd64-full.AppImage --help          # usage
./OnOffScreens_3.0.0_amd64-full.AppImage --version       # app version
```

`ONOFFSCREENS_BACKEND` and `ONOFFSCREENS_IDIOMA` work for CLI invocations too.

## Profiles and data

Profiles are stored by a **stable monitor ID** (the KDE UUID or, on Hyprland, the
MD5 hash of the monitor EDID), so the same profile works when a monitor changes
port. On Hyprland the monitor's current settings are also snapshotted so a screen
that was disabled comes back with the same mode, scale, rotation, VRR, bit depth
and color/SDR configuration. New screens receive the next free number by position;
numbers survive reboots.

**Reassign numbering** recomputes the numbers from the current layout. Turn every
screen on before using it.

| What | Where |
|---|---|
| Profiles | `~/.config/onoffscreens/perfiles.json` |
| Settings | `~/.config/onoffscreens/config.json` |
| Screen map | `~/.local/state/onoffscreens/mapa.json` |
| Hyprland monitor snapshots | `~/.local/state/onoffscreens/hyprland.json` |
| Autostart | `~/.config/autostart/onoffscreens.desktop` |

If you used the old Python version (or the previous `pantallas` name), its data is
migrated on first launch and the original files are left untouched.

## Languages

The interface is available in **Spanish, Catalan and English**.

- **Automatic** follows the system locale: Spanish variants (`es_*`) use Spanish,
  Catalan variants (`ca_*`) use Catalan and everything else uses English.
- You can force a language in **Options → Language**.
- For scripts or tests, `ONOFFSCREENS_IDIOMA` still overrides the locale:

```bash
ONOFFSCREENS_IDIOMA=ca ./OnOffScreens_3.0.0_amd64-full.AppImage
```

## Troubleshooting

- **No tray icon:** Plasma puts new icons in the hidden area (`^`). Right-click
  the tray → *Configure System Tray…* → *Entries* → *OnOffScreens* → *Always
  shown*. On Hyprland check that your panel has a StatusNotifierItem tray
  (DMS works out of the box).
- **Left click does not open the tray menu in a custom panel:** OnOffScreens
  advertises `ItemIsMenu = true` so compatible hosts open the menu with either
  button; right click always opens it. DMS and KDE Plasma are verified.
- **“Screens could not be detected”:** on KDE install `kscreen` and check that
  `kscreen-doctor -j` works in your Plasma session; on Hyprland check that
  `hyprctl -j monitors all` works inside the session. You can also force the
  backend with `ONOFFSCREENS_BACKEND=kde` or `ONOFFSCREENS_BACKEND=hyprland`.
- **Hyprland profile is lost after `hyprctl reload`:** Hyprland clears runtime
  monitor rules on reload/logout and reloads them from its config. Apply a profile
  again to restore it; with autostart enabled, the last profile is restored
  automatically at login, including across the config reloads that shells such as
  DMS perform during the first ~30 seconds of the session.
- **Hyprland display settings do not open:** install `nwg-displays` (optional) or
  make sure the config file used by Hyprland exists (`HYPRLAND_CONFIG`,
  `--config`, or `~/.config/hypr/config/monitors.lua` / `hyprland.lua` /
  `hyprland.conf`).
- **The portable AppImage does not start:** install `webkit2gtk-4.1` and `gtk3`,
  or use the full build. Without FUSE use `--appimage-extract-and-run`.
- **Numbers do not match after changing monitors:** turn every screen on and use
  *Options → Reassign numbering*.
- **A profile does not turn on a screen:** that screen is not connected. Profiles
  keep UUIDs, so it works again when the monitor is reconnected.
- **Wrong colors or `Modeset failed` in the journal after login:** KDE is
  restoring an output setup with HDR and/or a high refresh rate; OnOffScreens does
  not change modes or HDR. Use **Reconfigure displays** to force a reapply. If it
  repeats, lower the refresh rate or disable HDR for those outputs in KDE.
- **KWin freezes when changing profiles:** 2.1 sends only the changes that are
  needed instead of re-enabling every screen. If it still happens, the freeze is
  in KDE/KWin; the recovery action and the journal lines from the app help
  diagnose it.

Bugs and feature requests:
[github.com/pabeernosmatao/OnOffScreens/issues](https://github.com/pabeernosmatao/OnOffScreens/issues).

## Building

General requirements: **Node.js 20+**, stable **Rust** and the Tauri 2 system
dependencies.

**Arch / CachyOS**

```bash
sudo pacman -S --needed base-devel curl wget file openssl nodejs npm rust \
  webkit2gtk-4.1 gtk3 librsvg
```

**Ubuntu 24.04**

```bash
sudo apt install build-essential curl wget file libssl-dev \
  libwebkit2gtk-4.1-dev librsvg2-dev libxdo-dev patchelf
```

**Fedora**

```bash
sudo dnf install gcc-c++ make curl wget file openssl-devel \
  webkit2gtk4.1-devel librsvg2-devel patchelf
```

Then:

```bash
npm install
npm run tauri dev       # development
npm run appimage        # full + portable AppImage in release/
```

To work on the UI without a compositor, use the simulated backend (debug builds
only):

```bash
ONOFFSCREENS_MOCK=1 npm run tauri dev
```

`npm run appimage` builds the full AppImage with Tauri and derives the portable
one with [`scripts/package-appimages.sh`](scripts/package-appimages.sh). The
[GitHub Actions workflow](.github/workflows/build-appimage.yml) builds both on
Ubuntu 22.04 and publishes a release when a `v*` tag is pushed.

### Project layout

```text
src/                  React + TypeScript UI
src-tauri/            Rust backend (desktop detection, KDE/Hyprland, profiles, tray, autostart)
src-tauri/icons/      app and tray icons (embedded in the binary)
scripts/              portable AppImage packaging
release/              release notes (AppImages are published as GitHub releases)
legacy/               original Python version + installers
docs/                 screenshots and documentation
.github/workflows/    AppImage build
CHANGELOG.md          version history
```

## Contributing

This is a personal project, but bug reports and pull requests are welcome. Issues
and PRs can be written in **English or Spanish**. Please include your distro and
desktop version; on KDE, `kscreen-doctor --version` and `kscreen-doctor -j`; on
Hyprland, `hyprctl version` and `hyprctl -j monitors all` when reporting a display
problem.

## License

OnOffScreens is **MIT** — see [LICENSE](LICENSE).
