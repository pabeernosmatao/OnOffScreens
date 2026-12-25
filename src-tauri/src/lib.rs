mod autostart;
mod cli;
mod commands;
mod displays;
mod fsutil;
mod lang;
mod model;
mod notify;
mod paths;
mod profiles;
mod session;
mod settings;
mod state;
mod tray;
mod window;

pub fn run() {
    paths::migrate_old_data();
    autostart::migrate_legacy_autostart();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if cli::handle(&args) {
        return;
    }
    let autostart_launch = args.iter().any(|arg| arg == "--autostart");
    let hidden_launch = autostart_launch || args.iter().any(|arg| arg == "--tray");

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            window::show(app);
        }))
        .setup(move |app| {
            autostart::refresh_if_enabled();
            let handle = app.handle().clone();
            window::apply_scale(&handle);
            let settings = settings::load();
            let mut tray_ok = false;
            if settings.tray {
                match tray::build(&handle) {
                    Ok(()) => tray_ok = true,
                    Err(err) => eprintln!("No se pudo crear el icono de la bandeja: {err}"),
                }
            }
            if !(hidden_launch && settings.tray && tray_ok) {
                window::show(&handle);
            }
            if autostart_launch
                && !matches!(session::detect(), session::Desktop::Unsupported)
            {
                std::thread::spawn(|| {
                    state::restore_last_profile_on_startup();
                });
            }
            Ok(())
        })
        .on_page_load(|webview, _payload| {
            let _ = webview.set_zoom(window::UI_ZOOM);
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let settings = settings::load();
                if settings.tray && tray::is_running() {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::save_profile,
            commands::delete_profile,
            commands::apply_profile,
            commands::set_option,
            commands::set_language,
            commands::reconfigure_displays,
            commands::reassign_numbers,
            commands::open_display_settings,
            commands::open_config_folder,
        ])
        .run(tauri::generate_context!())
        .expect("error while running OnOffScreens");
}
