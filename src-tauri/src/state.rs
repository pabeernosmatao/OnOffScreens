use crate::lang;
use crate::model::{AppState, MapFile, Profile, Screen, Settings};
use crate::{autostart, displays, paths, profiles, session, settings};
use std::collections::HashSet;
use std::io::Read;
use std::os::unix::net::UnixStream;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::AppHandle;

static APPLY_LOCK: Mutex<()> = Mutex::new(());

pub fn active_profile_id(
    profiles: &[Profile],
    outputs: &[displays::Output],
    settings: &Settings,
) -> Option<String> {
    let connected: HashSet<&str> = outputs
        .iter()
        .filter(|o| o.connected)
        .map(|o| o.uuid.as_str())
        .collect();
    let enabled: HashSet<&str> = outputs
        .iter()
        .filter(|o| o.connected && o.enabled)
        .map(|o| o.uuid.as_str())
        .collect();

    let matches: Vec<&Profile> = profiles
        .iter()
        .filter(|profile| {
            let target: HashSet<&str> = profile
                .screens
                .iter()
                .map(String::as_str)
                .filter(|uuid| connected.contains(uuid))
                .collect();
            !target.is_empty() && target == enabled
        })
        .collect();

    if let Some(last) = settings.last_profile.as_deref() {
        if let Some(profile) = matches.iter().find(|p| p.id == last) {
            return Some(profile.id.clone());
        }
    }
    matches.first().map(|p| p.id.clone())
}

fn build_screens(outputs: &[displays::Output], map: &MapFile) -> Vec<Screen> {
    let mut screens: Vec<Screen> = outputs
        .iter()
        .filter(|o| o.connected)
        .map(|output| {
            let saved = map.screens.get(&output.uuid);
            let use_saved_geometry = !output.enabled || output.width <= 0 || output.height <= 0;
            let width = if use_saved_geometry {
                saved.map(|s| s.w).unwrap_or(output.width).max(1)
            } else {
                output.width.max(1)
            };
            let height = if use_saved_geometry {
                saved.map(|s| s.h).unwrap_or(output.height).max(1)
            } else {
                output.height.max(1)
            };
            Screen {
                uuid: output.uuid.clone(),
                name: output.name.clone(),
                number: saved.map(|s| s.num),
                connected: output.connected,
                enabled: output.enabled,
                x: if use_saved_geometry {
                    saved.map(|s| s.x).unwrap_or(output.x)
                } else {
                    output.x
                },
                y: if use_saved_geometry {
                    saved.map(|s| s.y).unwrap_or(output.y)
                } else {
                    output.y
                },
                width,
                height,
                scale: output.scale,
                primary: output.primary,
            }
        })
        .collect();
    screens.sort_by_key(|s| (s.number.unwrap_or(u32::MAX), s.name.clone()));
    screens
}

pub fn build(_app: &AppHandle) -> AppState {
    let settings = settings::load();
    let language = lang::resolve(&settings.lang);
    let desktop = session::detect();
    let tray_running = crate::tray::is_running();
    let mut backend_error: Option<String> = None;
    let mut screens: Vec<Screen> = Vec::new();
    let mut profile_list: Vec<Profile> = profiles::load_file().profiles;
    let mut active = None;

    match displays::read_outputs() {
        Ok(outputs) => match displays::refresh_map(&outputs, false) {
            Ok(map) => {
                match profiles::ensure(&outputs, &map) {
                    Ok(loaded) => profile_list = loaded,
                    Err(err) => {
                        backend_error = Some(err);
                    }
                }
                screens = build_screens(&outputs, &map);
                active = active_profile_id(&profile_list, &outputs, &settings);
            }
            Err(err) => {
                backend_error = Some(err);
            }
        },
        Err(err) => {
            backend_error = Some(err);
        }
    }

    AppState {
        screens,
        profiles: profile_list,
        active_profile_id: active,
        settings,
        autostart: autostart::is_enabled(),
        tray_running,
        lang: language.code().to_string(),
        backend: desktop.code().to_string(),
        backend_label: desktop.label().to_string(),
        backend_error,
        version: env!("CARGO_PKG_VERSION").to_string(),
        config_path: paths::profiles_path().to_string_lossy().to_string(),
        map_path: paths::map_path().to_string_lossy().to_string(),
        config_dir: paths::config_dir().to_string_lossy().to_string(),
    }
}

/// Blocking core used by the GUI and the tray. Returns the profile name.
pub fn apply_profile(id: &str) -> Result<String, String> {
    let _guard = APPLY_LOCK.lock().map_err(|e| e.to_string())?;
    let profile = profiles::find(id)
        .ok_or_else(|| lang::strings(lang::current()).profile_not_found.to_string())?;
    let outputs = displays::read_outputs()?;
    displays::apply_targets(&outputs, &profile.screens)?;
    let mut stored = settings::load();
    stored.last_profile = Some(profile.id.clone());
    settings::save(&stored)?;
    Ok(profile.name)
}

/// Used by `--apply` in the CLI, where no AppHandle exists.
pub fn apply_profile_cli(id: &str) -> Result<String, String> {
    apply_profile(id)
}

/// Hyprland runtime monitor rules live only in the running compositor: a
/// `hyprctl reload` or logging out restores the config file. When OnOffScreens
/// starts with the session (`--autostart`), re-apply the last profile so the
/// saved screens/layout survive login. Only connected screens are considered;
/// if none of the profile's screens is present, leave the session untouched.
///
/// Hyprland shells commonly reload the config shortly after login (for
/// example while regenerating their own layout files), which discards the
/// runtime monitor rules. For the first seconds of the session we listen to
/// Hyprland's event socket and re-apply the last profile after config reloads
/// so the restored profile is not wiped out by the shell's startup reload.
pub fn restore_last_profile_on_startup() {
    if !matches!(session::detect(), session::Desktop::Hyprland) {
        return;
    }
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut stream = connect_hyprland_event_socket();
    std::thread::sleep(Duration::from_millis(800));
    restore_last_profile();

    let Some(stream) = stream.as_mut() else {
        return;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(200)));
    let mut pending = String::new();
    let mut buffer = [0u8; 512];
    let mut last_reload: Option<Instant> = None;
    let mut accept_after = Instant::now();

    while Instant::now() < deadline {
        match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => {
                pending.push_str(&String::from_utf8_lossy(&buffer[..n]));
                while let Some(pos) = pending.find('\n') {
                    let line: String = pending.drain(..=pos).collect();
                    if line.starts_with("configreloaded>>") && Instant::now() >= accept_after {
                        last_reload = Some(Instant::now());
                    }
                }
            }
            Err(err)
                if matches!(
                    err.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) => {}
            Err(_) => break,
        }
        if let Some(at) = last_reload {
            if at.elapsed() >= Duration::from_millis(1200) {
                eprintln!(
                    "onoffscreens: re-applying the last profile after a Hyprland config reload"
                );
                restore_last_profile();
                // Ignore any event caused by our own apply operation.
                accept_after = Instant::now() + Duration::from_millis(500);
                last_reload = None;
            }
        }
    }
}

fn connect_hyprland_event_socket() -> Option<UnixStream> {
    for _ in 0..10 {
        if let Some(path) = session::hyprland_event_socket() {
            if let Ok(stream) = UnixStream::connect(path) {
                return Some(stream);
            }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    None
}

fn restore_last_profile() {
    let stored = settings::load();
    let Some(id) = stored.last_profile else {
        return;
    };
    let Some(profile) = profiles::find(&id) else {
        return;
    };
    let result = (|| -> Result<(), String> {
        let _guard = APPLY_LOCK.lock().map_err(|e| e.to_string())?;
        let outputs = displays::read_outputs()?;
        let connected: HashSet<&str> = outputs
            .iter()
            .filter(|o| o.connected)
            .map(|o| o.uuid.as_str())
            .collect();
        if !profile
            .screens
            .iter()
            .any(|uuid| connected.contains(uuid.as_str()))
        {
            return Ok(());
        }
        displays::apply_targets(&outputs, &profile.screens)
    })();
    if let Err(err) = result {
        eprintln!("onoffscreens: could not restore the last profile at startup: {err}");
    }
}
