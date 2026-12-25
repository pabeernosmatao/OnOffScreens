use crate::model::{AppState, ProfileInput};
use crate::session::{self, Desktop};
use crate::{autostart, displays, lang, notify, profiles, settings, state, tray};
use std::path::PathBuf;
use tauri::AppHandle;

async fn blocking<T, F>(f: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, String> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn get_state(app: AppHandle) -> Result<AppState, String> {
    let app2 = app.clone();
    blocking(move || Ok(state::build(&app2))).await
}

#[tauri::command]
pub async fn save_profile(app: AppHandle, profile: ProfileInput) -> Result<AppState, String> {
    blocking(move || profiles::save_profile(profile)).await?;
    tray::refresh(&app);
    Ok(state::build(&app))
}

#[tauri::command]
pub async fn delete_profile(app: AppHandle, id: String) -> Result<AppState, String> {
    let id2 = id.clone();
    blocking(move || profiles::delete_profile(&id2)).await?;
    let mut stored = settings::load();
    let mut changed = false;
    if stored.last_profile.as_deref() == Some(id.as_str()) {
        stored.last_profile = None;
        changed = true;
    }
    let before_last_profiles = stored.last_profiles.len();
    stored.last_profiles.retain(|_, profile_id| profile_id != &id);
    if stored.last_profiles.len() != before_last_profiles {
        changed = true;
    }
    if stored.profile_usage.remove(&id).is_some() {
        changed = true;
    }
    if changed {
        settings::save(&stored)?;
    }
    tray::refresh(&app);
    Ok(state::build(&app))
}

#[tauri::command]
pub async fn apply_profile(app: AppHandle, id: String) -> Result<AppState, String> {
    let id2 = id.clone();
    let result = blocking(move || {
        let name = state::apply_profile(&id2)?;
        notify::profile_applied(&name);
        Ok(())
    })
    .await;

    if let Err(err) = result {
        notify::profile_failed(&err);
        return Err(err);
    }
    tray::refresh(&app);
    Ok(state::build(&app))
}

#[tauri::command]
pub async fn set_option(app: AppHandle, key: String, value: bool) -> Result<AppState, String> {
    match key.as_str() {
        "autostart" => {
            let value2 = value;
            blocking(move || autostart::set(value2)).await?;
        }
        "tray" => {
            if value {
                tray::build_threadsafe(&app)?;
            } else {
                tray::remove_threadsafe(&app)?;
            }
            let mut stored = settings::load();
            stored.tray = value;
            settings::save(&stored)?;
        }
        "shareLastProfile" => {
            let mut stored = settings::load();
            stored.share_last_profile = value;
            settings::save(&stored)?;
        }
        _ => return Err(format!("Unknown option: {key}")),
    }
    Ok(state::build(&app))
}

#[tauri::command]
pub async fn set_language(app: AppHandle, lang: String) -> Result<AppState, String> {
    let value = match lang.as_str() {
        "auto" | "es" | "ca" | "en" => lang,
        _ => return Err(format!("Unknown language: {lang}")),
    };
    let mut stored = settings::load();
    stored.lang = value;
    settings::save(&stored)?;
    tray::refresh(&app);
    Ok(state::build(&app))
}

#[tauri::command]
pub async fn reconfigure_displays(app: AppHandle) -> Result<AppState, String> {
    blocking(move || {
        let outputs = displays::read_outputs()?;
        displays::force_reconfigure(&outputs)
    })
    .await?;
    Ok(state::build(&app))
}

#[tauri::command]
pub async fn reassign_numbers(app: AppHandle) -> Result<AppState, String> {
    blocking(move || {
        let outputs = displays::read_outputs()?;
        displays::renumber(&outputs)?;
        Ok(())
    })
    .await?;
    tray::refresh(&app);
    Ok(state::build(&app))
}

fn open_kde_display_settings() -> Result<(), String> {
    for command in [
        "kcmshell6",
        "kcmshell5",
        "systemsettings6",
        "systemsettings",
    ] {
        if std::process::Command::new(command)
            .arg("kcm_kscreen")
            .spawn()
            .is_ok()
        {
            return Ok(());
        }
    }
    Err(lang::strings(lang::current()).kde_settings_failed.to_string())
}

fn open_hyprland_display_settings() -> Result<(), String> {
    let strings = lang::strings(lang::current());
    if session::binary_in_path("nwg-displays")
        && std::process::Command::new("nwg-displays")
            .spawn()
            .is_ok()
    {
        return Ok(());
    }

    // Custom shells (DMS, etc.) may keep their Lua config outside ~/.config/hypr.
    // Prefer the config the running compositor was started with, then the
    // usual locations. Rules themselves are always applied live via hyprctl,
    // so they work regardless of where the config file lives.
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(path) = session::hyprland_active_config_path() {
        candidates.push(path);
    }
    let dir = session::hyprland_config_dir();
    candidates.push(dir.join("config").join("monitors.lua"));
    candidates.push(dir.join("hyprland.lua"));
    candidates.push(dir.join("hyprland.conf"));

    if let Some(path) = candidates.into_iter().find(|path| path.is_file()) {
        return std::process::Command::new("xdg-open")
            .arg(path)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string());
    }
    if dir.is_dir() {
        return std::process::Command::new("xdg-open")
            .arg(dir)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string());
    }
    Err(strings.hyprland_settings_failed.to_string())
}

fn open_gnome_display_settings() -> Result<(), String> {
    let strings = lang::strings(lang::current());
    match std::process::Command::new("gnome-control-center")
        .arg("display")
        .spawn()
    {
        Ok(_) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            Err(strings.gnome_settings_failed.to_string())
        }
        Err(err) => Err(format!("gnome-control-center: {err}")),
    }
}

fn open_niri_display_settings() -> Result<(), String> {
    let strings = lang::strings(lang::current());
    let dir = session::niri_config_dir();
    let target = session::niri_active_config_path().unwrap_or(dir);
    if !target.exists() {
        return Err(strings.niri_settings_failed.to_string());
    }
    std::process::Command::new("xdg-open")
        .arg(&target)
        .spawn()
        .map(|_| ())
        .map_err(|_| strings.niri_settings_failed.to_string())
}

pub fn open_display_settings_inner() -> Result<(), String> {
    match session::detect() {
        Desktop::Kde => open_kde_display_settings(),
        Desktop::Hyprland => open_hyprland_display_settings(),
        Desktop::Gnome => open_gnome_display_settings(),
        Desktop::Niri => open_niri_display_settings(),
        Desktop::Unsupported => {
            Err(lang::strings(lang::current()).unsupported_desktop.to_string())
        }
    }
}

#[tauri::command]
pub async fn open_display_settings() -> Result<(), String> {
    open_display_settings_inner()
}

#[tauri::command]
pub async fn open_config_folder() -> Result<(), String> {
    std::process::Command::new("xdg-open")
        .arg(crate::paths::config_dir())
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}
