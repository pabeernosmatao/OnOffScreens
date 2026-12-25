# OnOffScreens

**English** · [Español](README.es.md) · [Changelog](CHANGELOG.md)

[![Version](https://img.shields.io/badge/version-5.1.0-38e1b0)](https://github.com/pabeernosmatao/OnOffScreens/releases)
[![License](https://img.shields.io/badge/license-MIT-4aabff)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Linux%20x86__64-8ea3b9)](#requirements)
[![Tauri](https://img.shields.io/badge/Tauri-2-24c8db)](https://tauri.app)
[![KDE Plasma](https://img.shields.io/badge/KDE%20Plasma-5.27%2B%20%2F%206.x-1d99f3)](https://kde.org/plasma-desktop/)
[![Hyprland](https://img.shields.io/badge/Hyprland-0.57%2B-58e1c7)](https://hypr.land/)
[![GNOME](https://img.shields.io/badge/GNOME%20Mutter-51.2-4a86cf)](https://www.gnome.org/)
[![niri](https://img.shields.io/badge/niri-26.04-ff6b9d)](https://github.com/YaLTeR/niri)

> **Personal project — tested on KDE Plasma 6 (Wayland) with four screens, on
> Hyprland 0.57 (Wayland, Lua config with DMS), on GNOME Shell/Mutter 51.2
> (Wayland) and on niri 26.04 (Wayland) with four screens.** The tray was verified
> on KDE Plasma and DMS; on GNOME it needs the AppIndicator extension. Bug reports
> and patches are welcome.

**Monitor profiles for KDE Plasma, Hyprland, GNOME and niri, from the window or the system tray.**

OnOffScreens is a small **Rust + Tauri 2** application distributed as an
**AppImage**. It detects your monitors, shows their real layout, and turns them on
or off in groups ("profiles") so you can switch between the profiles you have
created with one click — without unplugging cables.

![OnOffScreens main window](docs/onoffscreens-ventana.png)

*Profiles tab: detected screens, saved profiles with their environments and the switch to keep the last profile across environments.*

---

## What's new in 5.1

- **GNOME and niri support** alongside KDE Plasma and Hyprland. The desktop is
  detected at runtime (and can be forced with `ONOFFSCREENS_BACKEND=gnome` or
  `ONOFFSCREENS_BACKEND=niri`), so the same AppImage works on all four desktops.
- **GNOME/Mutter backend over D-Bus.** OnOffScreens talks directly to
  `org.gnome.Mutter.DisplayConfig` (`GetCurrentState` and
  `ApplyMonitorsConfig`); no extra helper or shell extension is needed.
- **Persistent GNOME layouts.** Profiles are applied with Mutter's persistent
  mode, so GNOME restores the chosen screens and positions after logout/login.
  No startup watcher or config-file editing is required.
- **Stable GNOME profiles and monitor settings.** Profiles use the MD5 hash of
  the monitor EDID (normalizing DRM `HDMI-A-*` names to Mutter's `HDMI-*`).
  Mode, scale, rotation, color mode and RGB range are snapshotted in
  `~/.local/state/onoffscreens/gnome.json` so a disabled screen comes back with
  the same settings. The current primary monitor, root layout mode and monitor
  color properties are preserved.
- **No-op detection and verification.** Applying a profile that already matches
  the current GNOME layout does not reconfigure the displays again, and Mutter
  is queried afterwards to verify the result.
- **niri backend over IPC.** OnOffScreens uses `niri msg` only (`--json outputs`
  and `output …` actions) and never edits `config.kdl` or shell-generated files
  such as DMS's `dms/outputs.kdl`. It therefore works with DMS, Waybar, Noctalia
  or any other niri shell, and keeps working if you reinstall with a different
  shell. Profiles use EDID-based IDs, monitor settings (mode, scale, rotation
  and VRR) are snapshotted in `~/.local/state/onoffscreens/niri.json`, and the
  last profile is restored at login and after config reloads (`ConfigLoaded`).
- **Profiles for one or several desktops.** When creating or editing a profile
  you can tick any combination of KDE Plasma, Hyprland, GNOME and niri, so the
  same profile works on several desktops without duplicating it. The window, tray
  and CLI show the profiles enabled for the active desktop; a **Show hidden**
  button in the window reveals the profiles that are not enabled for the current
  desktop so they can be applied there too. Applying a hidden profile also
  enables it for that desktop. Existing single-desktop profiles are migrated
  automatically from their name or monitor IDs.
- **Last profile shared or kept per desktop.** A switch on the main Profiles
  screen controls **Keep the last profile across environments**. When enabled
  (the default), the most recently applied profile is restored at login on any
  desktop, even if it was selected from another environment. When disabled, each
  desktop remembers its own last applied profile.
- **Desktop-aware display settings:** GNOME opens `gnome-control-center
  display` and niri opens its active `config.kdl`.
- **KDE Plasma and Hyprland behavior preserved**, while the interface, tray,
  notifications and CLI now include GNOME and niri texts in Spanish, Catalan and
  English.

## What the AppImage does

- **Detects the desktop at runtime** and talks to KDE's KScreen
  (`kscreen-doctor`), Hyprland (`hyprctl`), GNOME/Mutter's D-Bus `DisplayConfig`
  interface or niri (`niri msg`).
- **Detects connected screens** and their real position and size, and draws a
  numbered map so you can tell which monitor is which at a glance.
- **Stores profiles by a stable monitor ID** (UUID on KDE, EDID hash on Hyprland,
  GNOME and niri), not by port or name, so a profile keeps working if you move a
  cable or reinstall the system.
- **Each profile works on the desktops you choose.** Profiles live in the same
  file tagged with their supported desktops (KDE Plasma, Hyprland, GNOME and/or
  niri). The window, tray and CLI show the profiles enabled for the active
  desktop, and **Show hidden** lets you view and apply the others from there.
- **Turns screens on and off by profile.** Screens that are not selected are
  disabled and the remaining ones are re-packed without gaps, preserving rows.
- **Window, native system tray and CLI** for the same profiles. Clicking the tray
  icon with the left or right mouse button opens the menu, which marks the last
  applied profile and can apply any other.
- **Autostart with the session**, starting hidden in the tray if you want. On
  KDE and GNOME OnOffScreens reapplies the selected last profile after login; on
  Hyprland and niri it restores it across startup config reloads.
- **Reconfigure displays** recovery action for when the compositor comes up with
  wrong colors or an odd picture after login.
- **Desktop-aware display settings:** Plasma's KScreen settings on KDE,
  `nwg-displays` or the active Hyprland config on Hyprland,
  `gnome-control-center display` on GNOME, and the active `config.kdl` on niri.
- **Spanish, Catalan and English**, automatic or selectable.
- **Single-file AppImage:** no installation and no root. Profiles and settings
  stay in your home directory.
- **No telemetry, no accounts, no network access.**

> OnOffScreens does **not** provide controls for resolution, refresh rate, scale,
> rotation or HDR. It only enables/disables outputs and moves them. On KDE,
> Plasma keeps your display settings. On Hyprland, the current settings of each
> monitor (mode, scale, rotation, VRR, bit depth and color settings) are saved
> automatically so a disabled screen is re-enabled the same way. On GNOME, the
> current mode, scale, rotation, color mode and RGB range are snapshotted for the
> same purpose. On niri, mode, scale, rotation and VRR are snapshotted.

## Supported desktops

OnOffScreens detects the active session automatically (`XDG_CURRENT_DESKTOP`,
`HYPRLAND_INSTANCE_SIGNATURE`, `NIRI_SOCKET`, `KDE_FULL_SESSION`,
`GNOME_DESKTOP_SESSION_ID`, `DESKTOP_SESSION`, `XDG_SESSION_DESKTOP` and the
available tools). You can force a backend with `ONOFFSCREENS_BACKEND=kde`,
`ONOFFSCREENS_BACKEND=hyprland`, `ONOFFSCREENS_BACKEND=gnome` or
`ONOFFSCREENS_BACKEND=niri`.

- **KDE Plasma 5.27+ or 6.x** (Wayland or X11) with `kscreen-doctor` from the
  `kscreen` package.
- **Hyprland** with `hyprctl` (both the classic Hyprlang parser and the Lua config
  API in Hyprland 0.57+). Rules are applied live through Hyprland's IPC instead of
  editing a config file, so they work with any shell or config layout — including
  DMS or other setups that keep their Lua config outside `~/.config/hypr`.
  Profiles use EDID-based IDs and `desc:` monitor selectors when they are
  unambiguous, so they survive changing ports. Monitor settings are snapshotted
  automatically and restored when an output is switched back on.
- **GNOME with Mutter** (Wayland or X11) through the
  `org.gnome.Mutter.DisplayConfig` D-Bus interface. Tested on GNOME Shell/Mutter
  51.2 (Wayland). No extra packages or shell extensions are required for
  profiles. Profiles use EDID-based IDs, Mutter persists the chosen layout across
  logins, and monitor settings (mode, scale, rotation, color mode and RGB range)
  are snapshotted so a disabled screen is re-enabled the same way.
- **niri** (tested on niri 26.04, Wayland) through `niri msg` IPC. Profiles are
  applied live with `niri msg output` instead of editing `config.kdl` or shell
  files such as DMS's `dms/outputs.kdl`, so the integration is independent of the
  shell and survives reinstalling with another shell. Profiles use EDID-based
  IDs, monitor settings are snapshotted in `niri.json`, and with autostart the
  last profile is restored after login and after niri config reloads.

On XFCE, sway and similar desktops the window opens, but there is no display
backend: it cannot detect or apply profiles. It is not available for Windows or
macOS.

The tray icon is a native **StatusNotifierItem** (the tray stack is built into the
application; no AppIndicator library is needed) and advertises `ItemIsMenu = true`,
so compatible hosts open the same menu with the left or right mouse button. Plasma
supports it natively; on Hyprland you need a StatusNotifierItem-compatible tray
(DMS works out of the box; Waybar or another shell panel with tray support also
works). On GNOME you need a compatible host such as the AppIndicator extension;
on niri you need a shell panel with StatusNotifierItem support (such as DMS,
Waybar or Noctalia), and on other desktops a compatible tray as well.

## Screenshots

### Create and edit profiles

![New profile](docs/onoffscreens-perfiles.png)

*Choose the screens to turn on and tick the desktops where the profile should work (KDE Plasma, Hyprland, GNOME and/or niri).*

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
chmod +x OnOffScreens_5.1.0_amd64-full.AppImage
./OnOffScreens_5.1.0_amd64-full.AppImage
```

Two builds are published, both **x86_64**:

| Build | Size | Libraries | Recommended for |
|---|---|---|---|
| `OnOffScreens_5.1.0_amd64-full.AppImage` | ~112 MB | Bundles GTK and WebKitGTK; built-in tray | Any distro; the safe choice |
| `OnOffScreens_5.1.0_amd64-portable.AppImage` | ~3.5 MB | Uses system GTK/WebKitGTK; built-in tray | Arch/CachyOS and up-to-date systems |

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
./OnOffScreens_5.1.0_amd64-full.AppImage --appimage-extract-and-run
```

AppImageLauncher, Gearlever and similar tools are optional; they only integrate
the AppImage into the application menu.

Verify the download:

```bash
sha256sum -c OnOffScreens_5.1.0_amd64-full.AppImage.sha256
```

## Requirements

| What | Needed for |
|---|---|
| **KDE Plasma 5.27+ / 6.x** with `kscreen`, **Hyprland** with `hyprctl`, **GNOME** with Mutter, or **niri** with `niri msg` | Detecting and applying profiles |
| Linux **x86_64**, glibc 2.35+ | Running the official AppImages |
| `webkit2gtk-4.1` and `gtk3` | Only the portable build |
| StatusNotifierItem-compatible tray | The tray icon (native in Plasma; shell panel on Hyprland and niri, e.g. DMS; AppIndicator extension on GNOME) |
| `gnome-control-center` (GNOME) | Opening GNOME display settings from the app |
| `notify-send` (optional) | Desktop notifications |

No root access is required to run OnOffScreens.

## Using it

### Window

1. **Profiles** shows the detected screens, their layout and the active desktop's
   profiles.
2. **New profile** opens the layout editor; select the screens to turn on, tick
   the desktops where the profile should appear (KDE Plasma, Hyprland, GNOME
   and/or niri), name the profile and save it.
3. Every profile has **Apply**, **Edit** and **Delete**. The active one is
   highlighted with an **Active** badge. Each card shows the desktops it is
   enabled for.
4. If there are profiles not enabled for the current desktop, **Show hidden**
   displays them. Applying one from there also enables it for the current
   desktop; screen IDs are translated between KDE UUIDs and EDID hashes so a
   profile works across desktops.
5. The **Keep the last profile across environments** switch controls whether the
   last applied profile follows you to any desktop at login or each desktop
   remembers its own last profile separately.
6. **Options** controls autostart, the tray icon, the language, reconfigure
   displays, numbering, the desktop's display settings and the configuration
   folder. Its data card shows the detected desktop and the paths in use.

Applying a profile:
- Turns on the screens in the profile.
- Turns off the connected screens that are not in it.
- Repositions the remaining screens without gaps, keeping rows.

Only the changes that are actually needed are sent to the compositor. Applying a
profile that already matches the current layout does not reconfigure the displays
again. On GNOME, Mutter applies the profile persistently, so it is restored after
logging out and back in.

### System tray

Click the tray icon with the left or right mouse button to open the menu. It
uses the native StatusNotifierItem menu and is verified on KDE Plasma and DMS.
The menu contains:

- The active desktop's profiles, ordered from most to least used
  (alphabetically on ties), with the last applied one checked.
- **Open OnOffScreens**.
- **Screens and layout…**.
- **Reconfigure displays**.
- **KDE display settings…** / **Hyprland display settings…** / **GNOME display
  settings…** / **niri display settings…** (KDE opens Plasma's panel, Hyprland
  launches `nwg-displays` if installed or otherwise opens the active Hyprland
  config file, GNOME runs `gnome-control-center display`, and niri opens its
  active `config.kdl`).
- **Quit**.

If the tray icon is enabled, closing the window keeps OnOffScreens running in the
tray. Use **Quit** to exit.

### Reconfigure displays

Use **Options → Advanced → Reconfigure displays** (or the tray entry) when the
picture or the colors look wrong after logging in. It asks the compositor to
reapply the current enabled outputs (`kscreen-doctor` on KDE, `hyprctl` +
`forcerendererreload` on Hyprland, a persistent `ApplyMonitorsConfig` through
Mutter on GNOME, and `niri msg output` on niri). The screen may flicker for a
moment; it does not change your active profile.

This is the quickest recovery when KDE, Hyprland, GNOME or niri starts with an
HDR/high-refresh setup that did not apply correctly. If it happens on every login,
lower the refresh rate or disable HDR for those outputs in the desktop's display
settings.

### Start with the session

Enable **Start with the system** in *Options*. The entry is created in
`~/.config/autostart/onoffscreens.desktop` and points at the current AppImage. If
you move the AppImage, open it once and the path is updated automatically.

With autostart and tray enabled, the app starts hidden and only the tray icon
appears. No display queries are made while it stays in the tray; the state is read
when you open the window or run an action.

On KDE and GNOME, the desktop persists its own layout, but when the last profile
was chosen in another environment (with **Keep the last profile across
environments** enabled) OnOffScreens reapplies it shortly after login when
autostart is enabled. With the switch disabled, each desktop restores its own
last profile separately.

On Hyprland and niri, monitor changes applied at runtime are kept only by the
running compositor: a logout or a config reload returns to the rules in your
config. With autostart enabled, OnOffScreens re-applies the last applied profile
shortly after login and then watches the compositor's events for about 30 seconds
(Hyprland's event socket or niri's `event-stream` `ConfigLoaded` event). When a
shell reloads the config during startup (for example DMS regenerating its
layout), OnOffScreens waits for the reload to settle and applies the profile again,
so your screens and layout survive the next session. After a manual
`hyprctl reload` or `niri msg action load-config-file` later in the session, apply
a profile again (or run `--apply`) to restore it.

### CLI

```bash
./OnOffScreens_5.1.0_amd64-full.AppImage                 # open the window
./OnOffScreens_5.1.0_amd64-full.AppImage --tray          # start in the tray only
./OnOffScreens_5.1.0_amd64-full.AppImage --list          # list active desktop profiles
./OnOffScreens_5.1.0_amd64-full.AppImage --apply "Work"  # apply by name
./OnOffScreens_5.1.0_amd64-full.AppImage --apply 2       # apply by index
./OnOffScreens_5.1.0_amd64-full.AppImage --status        # detected screens
./OnOffScreens_5.1.0_amd64-full.AppImage --renumber      # recompute numbering
./OnOffScreens_5.1.0_amd64-full.AppImage --help          # usage
./OnOffScreens_5.1.0_amd64-full.AppImage --version       # app version
```

`ONOFFSCREENS_BACKEND` and `ONOFFSCREENS_IDIOMA` work for CLI invocations too.

## Profiles and data

Profiles are stored by a **stable monitor ID** (the KDE UUID or, on Hyprland,
GNOME and niri, the MD5 hash of the monitor EDID), so the same profile works when
a monitor changes port or you switch compositors. Each profile stores the list of
desktops it is enabled for (`backends`); profiles from older versions with a
single `backend` field or without any desktop field are migrated automatically
from their name (`niri`, `gnome`, `hypr`, `kde`/`plasma`) or their monitor IDs
(KDE UUID or Hyprland/GNOME/niri EDID hash). Profiles not enabled for the active
desktop are hidden by default and can be shown or applied from the window (or by
name with `--apply`); applying one enables it for the current desktop. When a
profile created on one desktop is applied on another, its screen IDs are
translated through the EDID hash, the connector name stored in `mapa.json` and
`/sys/class/drm`, so KDE KScreen UUIDs and EDID-based IDs match the same
physical monitors. The most recent selection is stored globally in `lastProfile`,
while each desktop keeps its own `lastProfiles` entry; the `shareLastProfile`
setting decides whether the last profile is shared across environments or kept
separately per desktop. On Hyprland the monitor's
current settings are snapshotted (mode, scale, rotation, VRR, bit depth and
color/SDR configuration); on GNOME, mode, scale, rotation, color mode and RGB
range; on niri, mode, scale, rotation and VRR. A screen that was disabled
therefore comes back with the same settings. New screens receive the next free
number by position; numbers survive reboots.

**Reassign numbering** recomputes the numbers from the current layout. Turn every
screen on before using it.

| What | Where |
|---|---|
| Profiles | `~/.config/onoffscreens/perfiles.json` |
| Settings | `~/.config/onoffscreens/config.json` |
| Screen map | `~/.local/state/onoffscreens/mapa.json` |
| Hyprland monitor snapshots | `~/.local/state/onoffscreens/hyprland.json` |
| GNOME monitor snapshots | `~/.local/state/onoffscreens/gnome.json` |
| niri monitor snapshots | `~/.local/state/onoffscreens/niri.json` |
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
ONOFFSCREENS_IDIOMA=ca ./OnOffScreens_5.1.0_amd64-full.AppImage
```

## Troubleshooting

- **No tray icon:** Plasma puts new icons in the hidden area (`^`). Right-click
  the tray → *Configure System Tray…* → *Entries* → *OnOffScreens* → *Always
  shown*. On Hyprland check that your panel has a StatusNotifierItem tray
  (DMS works out of the box). On GNOME enable the AppIndicator extension.
- **Left click does not open the tray menu in a custom panel:** OnOffScreens
  advertises `ItemIsMenu = true` so compatible hosts open the menu with either
  button; right click always opens it. DMS and KDE Plasma are verified.
- **“Screens could not be detected”:** on KDE install `kscreen` and check that
  `kscreen-doctor -j` works in your Plasma session; on Hyprland check that
  `hyprctl -j monitors all` works inside the session; on GNOME check that you are
  in a GNOME/Mutter session and that the session bus exposes
  `org.gnome.Mutter.DisplayConfig`. You can also force the backend with
  `ONOFFSCREENS_BACKEND=kde`, `ONOFFSCREENS_BACKEND=hyprland` or
  `ONOFFSCREENS_BACKEND=gnome`.
- **GNOME display settings do not open:** install `gnome-control-center` (the
  `gnome-control-center` package on most distributions).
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
src-tauri/            Rust backend (desktop detection, KDE/Hyprland/GNOME/niri, profiles, tray, autostart)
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
Hyprland, `hyprctl version` and `hyprctl -j monitors all`; on niri, `niri --version`
and `niri msg --json outputs` when reporting a display problem.

## License

OnOffScreens is **MIT** — see [LICENSE](LICENSE).
