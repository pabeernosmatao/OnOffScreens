use crate::lang;
use crate::session::{self, Desktop};
use crate::{displays, notify, profiles, settings, state, window};
use ksni::blocking::{Handle, TrayMethods};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tauri::image::Image;
use tauri::{AppHandle, Emitter};

/// The tray advertises `ItemIsMenu = true` on its StatusNotifierItem, so KDE
/// Plasma, Quickshell/DMS and other hosts open the exported DBusMenu on both
/// left and right click. The previous libappindicator-backed Tauri tray ignored
/// left click on Linux. For older Plasma and AppIndicator hosts, `ksni`
/// returns `ItemIsMenu` from `Activate` as required by the spec.
struct TrayState {
    app: AppHandle,
    icon: ksni::Icon,
    tooltip: String,
    profiles: Vec<TrayProfile>,
    active_profile: Option<String>,
    labels: TrayLabels,
}

struct TrayProfile {
    id: String,
    name: String,
}

fn sort_profiles_by_usage(profiles: &mut [TrayProfile], usage: &BTreeMap<String, u64>) {
    profiles.sort_by(|a, b| {
        let a_uses = usage.get(&a.id).copied().unwrap_or(0);
        let b_uses = usage.get(&b.id).copied().unwrap_or(0);
        b_uses
            .cmp(&a_uses)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.name.cmp(&b.name))
    });
}

struct TrayLabels {
    new_profile: String,
    open_app: String,
    show_screens: String,
    reconfigure: String,
    display_settings: String,
    quit: String,
}

static TRAY: Mutex<Option<Handle<TrayState>>> = Mutex::new(None);
static TRAY_ENABLED: AtomicBool = AtomicBool::new(false);
static TRAY_RETRYING: AtomicBool = AtomicBool::new(false);

fn escape_label(text: &str) -> String {
    // ksni uses underscores as access-key markers; double them for literal text.
    text.replace('_', "__")
}

fn load_icon() -> Result<ksni::Icon, String> {
    let image =
        Image::from_bytes(include_bytes!("../icons/64x64.png")).map_err(|e| e.to_string())?;
    let mut data = image.rgba().to_vec();
    for pixel in data.chunks_exact_mut(4) {
        // RGBA (png) to ARGB32 network byte order expected by StatusNotifierItem.
        pixel.rotate_right(1);
    }
    Ok(ksni::Icon {
        width: image.width() as i32,
        height: image.height() as i32,
        data,
    })
}

impl TrayState {
    fn load(app: &AppHandle) -> Result<Self, String> {
        let strings = lang::strings(lang::current());
        let desktop = session::detect();
        let backend = desktop.code();
        let profiles_for_desktop = profiles::for_backend(profiles::load_file().profiles, backend);
        let stored = settings::load();
        let active_profile = stored.last_profile_id(backend, &profiles_for_desktop);
        let display_settings_label = match desktop {
            Desktop::Hyprland => strings.hyprland_settings,
            Desktop::Gnome => strings.gnome_settings,
            Desktop::Niri => strings.niri_settings,
            _ => strings.kde_settings,
        };
        let mut tray_profiles: Vec<TrayProfile> = profiles_for_desktop
            .into_iter()
            .map(|profile| TrayProfile {
                id: profile.id,
                name: profile.name,
            })
            .collect();
        sort_profiles_by_usage(&mut tray_profiles, &stored.profile_usage);
        Ok(Self {
            app: app.clone(),
            icon: load_icon()?,
            tooltip: strings.tooltip.to_string(),
            profiles: tray_profiles,
            active_profile,
            labels: TrayLabels {
                new_profile: strings.new_profile.to_string(),
                open_app: strings.open_app.to_string(),
                show_screens: strings.show_screens.to_string(),
                reconfigure: strings.reconfigure.to_string(),
                display_settings: display_settings_label.to_string(),
                quit: strings.quit.to_string(),
            },
        })
    }
}

fn dispatch_menu(app: &AppHandle, id: &str) {
    let app2 = app.clone();
    let id2 = id.to_string();
    let _ = app.run_on_main_thread(move || handle_menu_event(&app2, &id2));
}

fn action_item(app: &AppHandle, label: &str, id: &str) -> ksni::MenuItem<TrayState> {
    let app = app.clone();
    let id = id.to_string();
    ksni::menu::StandardItem {
        label: escape_label(label),
        activate: Box::new(move |_: &mut TrayState| dispatch_menu(&app, &id)),
        ..Default::default()
    }
    .into()
}

impl ksni::Tray for TrayState {
    const MENU_ON_ACTIVATE: bool = true;

    fn id(&self) -> String {
        "onoffscreens".to_string()
    }

    fn title(&self) -> String {
        self.tooltip.clone()
    }

    fn status(&self) -> ksni::Status {
        ksni::Status::Active
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        vec![self.icon.clone()]
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip {
            icon_pixmap: vec![self.icon.clone()],
            title: self.tooltip.clone(),
            description: self.tooltip.clone(),
            ..Default::default()
        }
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        let mut items: Vec<ksni::MenuItem<Self>> = Vec::new();
        for profile in &self.profiles {
            let app = self.app.clone();
            let id = format!("profile:{}", profile.id);
            items.push(
                ksni::menu::CheckmarkItem {
                    label: escape_label(&profile.name),
                    checked: self.active_profile.as_deref() == Some(profile.id.as_str()),
                    activate: Box::new(move |_: &mut TrayState| dispatch_menu(&app, &id)),
                    ..Default::default()
                }
                .into(),
            );
        }
        if self.profiles.is_empty() {
            items.push(action_item(
                &self.app,
                &self.labels.new_profile,
                "new",
            ));
        }
        items.push(ksni::MenuItem::Separator);
        items.push(action_item(&self.app, &self.labels.open_app, "open"));
        items.push(action_item(
            &self.app,
            &self.labels.show_screens,
            "screens",
        ));
        items.push(action_item(
            &self.app,
            &self.labels.reconfigure,
            "reconfigure",
        ));
        items.push(action_item(
            &self.app,
            &self.labels.display_settings,
            "display_settings",
        ));
        items.push(ksni::MenuItem::Separator);
        items.push(action_item(&self.app, &self.labels.quit, "quit"));
        items
    }
}

fn spawn_state(state: TrayState) -> Result<Handle<TrayState>, String> {
    state.spawn().map_err(|e| e.to_string())
}

/// Build the tray menu from local files only. Display state is intentionally
/// not queried here: while the app lives in the tray we must not touch KScreen
/// until the user opens the window or runs an action.
pub fn build(app: &AppHandle) -> Result<(), String> {
    TRAY_ENABLED.store(true, Ordering::SeqCst);
    if let Some(handle) = TRAY.lock().unwrap().as_ref().cloned() {
        let state = TrayState::load(app)?;
        let _ = handle.update(move |tray| *tray = state);
        return Ok(());
    }

    match TrayState::load(app).and_then(spawn_state) {
        Ok(handle) => {
            *TRAY.lock().unwrap() = Some(handle);
            Ok(())
        }
        Err(err) => {
            // The shell's StatusNotifierWatcher may start slightly after the
            // app on login. Retry in the background instead of giving up.
            if !TRAY_RETRYING.swap(true, Ordering::SeqCst) {
                let app = app.clone();
                std::thread::spawn(move || {
                    for _ in 0..120 {
                        if !TRAY_ENABLED.load(Ordering::SeqCst) {
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(500));
                        if TRAY.lock().unwrap().is_some() {
                            break;
                        }
                        if let Ok(state) = TrayState::load(&app) {
                            if let Ok(handle) = spawn_state(state) {
                                let mut guard = TRAY.lock().unwrap();
                                if TRAY_ENABLED.load(Ordering::SeqCst) && guard.is_none() {
                                    *guard = Some(handle);
                                    break;
                                }
                            }
                        }
                    }
                    TRAY_RETRYING.store(false, Ordering::SeqCst);
                });
            }
            eprintln!("onoffscreens: tray not ready yet ({err}); retrying");
            Ok(())
        }
    }
}

pub fn is_running() -> bool {
    TRAY.lock()
        .map(|intray| intray.is_some())
        .unwrap_or(false)
}

pub fn remove(_app: &AppHandle) {
    TRAY_ENABLED.store(false, Ordering::SeqCst);
    let handle = TRAY.lock().unwrap().take();
    if let Some(handle) = handle {
        handle.shutdown().wait();
    }
}

/// Rebuild the menu from local files.
pub fn refresh(app: &AppHandle) {
    if !settings::load().tray || !TRAY_ENABLED.load(Ordering::SeqCst) {
        return;
    }
    let state = match TrayState::load(app) {
        Ok(state) => state,
        Err(err) => {
            eprintln!("onoffscreens: could not refresh the tray menu: {err}");
            return;
        }
    };
    let handle = TRAY.lock().unwrap().as_ref().cloned();
    if let Some(handle) = handle {
        let _ = handle.update(move |tray| *tray = state);
    }
}

pub fn build_threadsafe(app: &AppHandle) -> Result<(), String> {
    build(app)
}

pub fn remove_threadsafe(app: &AppHandle) -> Result<(), String> {
    remove(app);
    Ok(())
}

fn apply_from_tray(app: &AppHandle, id: &str) {
    let app = app.clone();
    let id = id.to_string();
    std::thread::spawn(move || {
        match state::apply_profile(&id) {
            Ok(name) => notify::profile_applied(&name),
            Err(err) => notify::profile_failed(&err),
        }
        refresh(&app);
        let _ = app.emit("state-changed", ());
    });
}

fn reconfigure_from_tray(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let result = (|| -> Result<(), String> {
            let outputs = displays::read_outputs()?;
            displays::force_reconfigure(&outputs)
        })();
        match result {
            Ok(()) => notify::reconfigured(),
            Err(err) => notify::reconfigure_failed(&err),
        }
        refresh(&app);
        let _ = app.emit("state-changed", ());
    });
}

pub fn handle_menu_event(app: &AppHandle, id: &str) {
    match id {
        "open" => window::show(app),
        "new" => {
            window::show(app);
            let _ = app.emit("open-new-profile", ());
        }
        "screens" => {
            window::show(app);
            let _ = app.emit("open-screens", ());
        }
        "reconfigure" => reconfigure_from_tray(app),
        "display_settings" | "kde" => {
            let _ = crate::commands::open_display_settings_inner();
        }
        "quit" => app.exit(0),
        _ if id.starts_with("profile:") => apply_from_tray(app, &id["profile:".len()..]),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(id: &str, name: &str) -> TrayProfile {
        TrayProfile {
            id: id.to_string(),
            name: name.to_string(),
        }
    }

    #[test]
    fn tray_profiles_are_ordered_by_usage_then_name() {
        let mut profiles = vec![
            profile("a", "Zeta"),
            profile("b", "Beta"),
            profile("c", "alpha"),
            profile("d", "Gamma"),
        ];
        let usage = BTreeMap::from([
            ("b".to_string(), 5),
            ("c".to_string(), 5),
            ("d".to_string(), 12),
        ]);

        sort_profiles_by_usage(&mut profiles, &usage);

        let ids: Vec<&str> = profiles.iter().map(|profile| profile.id.as_str()).collect();
        assert_eq!(ids, vec!["d", "c", "b", "a"]);
    }
}
