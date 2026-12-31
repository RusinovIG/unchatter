mod filter;
mod listener;
mod settings;
mod updates;

use listener::{Listener, permission};
use settings::Settings;
use std::{
    path::PathBuf,
    sync::{Arc, Mutex, atomic::Ordering::Relaxed},
    time::Duration,
};
use tauri::{
    AppHandle, Manager, State, WebviewWindowBuilder,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
};
use tauri_plugin_autostart::ManagerExt;

struct AppState {
    path: PathBuf,
    settings: Mutex<Result<Settings, String>>,
    listener: Arc<Listener>,
}

#[derive(serde::Serialize)]
struct Status {
    allowed: bool,
    paused: bool,
    remaining: Option<u64>,
    updates: updates::View,
    blocked: u64,
    stats: Option<std::collections::BTreeMap<u16, filter::Counts>>,
    label: &'static str,
}

#[tauri::command]
fn status(state: State<AppState>, updates: State<updates::Updates>) -> Status {
    let l = &state.listener;
    let allowed = permission(false);
    Status {
        updates: updates.view(),
        allowed,
        remaining: l.remaining(),
        paused: l.paused(),
        stats: l.stats(),
        blocked: l.blocked.load(Relaxed),
        label: l.status(allowed),
    }
}

#[tauri::command]
fn collect_stats(state: State<AppState>, enabled: bool) {
    state.listener.collect_stats(enabled);
}

#[tauri::command]
fn request_access() -> Result<(), String> {
    if !permission(true) {
        std::process::Command::new("/usr/bin/open")
            .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn set_pause(state: State<AppState>, minutes: Option<u64>) -> Result<(), String> {
    state.listener.set_pause(minutes)
}

#[tauri::command]
fn get_settings(state: State<AppState>) -> Result<Settings, String> {
    state.settings.lock().unwrap().clone()
}

#[tauri::command]
fn save_settings(state: State<AppState>, settings: Settings) -> Result<(), String> {
    let mut current = state.settings.lock().unwrap();
    settings.save(&state.path)?;
    state.listener.configure(&settings);
    *current = Ok(settings);
    Ok(())
}

#[tauri::command]
fn launch_at_login(app: AppHandle, enabled: Option<bool>) -> Result<bool, String> {
    let manager = app.autolaunch();
    match enabled {
        Some(true) => manager.enable(),
        Some(false) => manager.disable(),
        None => Ok(()),
    }
    .map_err(|e| e.to_string())?;
    manager.is_enabled().map_err(|e| e.to_string())
}

fn show_settings(app: &AppHandle) -> tauri::Result<()> {
    let window = match app.get_webview_window("main") {
        Some(window) => window,
        None => WebviewWindowBuilder::from_config(app, &app.config().app.windows[0])?.build()?,
    };
    window.unminimize()?;
    window.show()?;
    window.set_focus()
}

fn setup_menu(app: &AppHandle, listener: Arc<Listener>) -> tauri::Result<()> {
    let update = MenuItem::with_id(app, "updates", "Check for updates…", false, None::<&str>)?;
    updates::start(
        app,
        app.path().app_config_dir()?.join("automatic-updates-off"),
        update.clone(),
    );
    let summary = MenuItem::new(app, "Unchatter", false, None::<&str>)?;
    let pause = MenuItem::with_id(app, "pause", "Pause filtering", true, None::<&str>)?;
    let timed = [5, 15, 60].map(|m| {
        MenuItem::with_id(
            app,
            format!("pause-{m}"),
            format!("Pause for {m} minutes"),
            true,
            None::<&str>,
        )
    });
    let [five, fifteen, hour] = timed;
    let settings = MenuItem::with_id(app, "settings", "Settings…", true, Some("CmdOrCtrl+,"))?;
    let quit = MenuItem::with_id(app, "quit", "Quit Unchatter", true, Some("CmdOrCtrl+Q"))?;
    let menu = Menu::with_items(
        app,
        &[
            &summary,
            &pause,
            &five?,
            &fifteen?,
            &hour?,
            &settings,
            &update,
            &PredefinedMenuItem::separator(app)?,
            &quit,
        ],
    )?;
    TrayIconBuilder::new()
        .icon_templated(tauri::include_image!("icons/tray.png"))
        .menu(&menu)
        .tooltip("Unchatter")
        .on_menu_event(|app, event| match event.id.as_ref() {
            "pause" => {
                let l = &app.state::<AppState>().listener;
                let _ = l.set_pause(l.paused().then_some(0));
            }
            id if id.starts_with("pause-") => {
                if let Ok(m) = id[6..].parse() {
                    let _ = app.state::<AppState>().listener.set_pause(Some(m));
                }
            }
            "updates" => {
                let _ = show_settings(app);
                let app = app.clone();
                tauri::async_runtime::spawn(async move {
                    let _ = updates::check_updates(app).await;
                });
            }
            "settings" => {
                if let Err(e) = show_settings(app) {
                    eprintln!("{e}");
                }
            }
            "quit" => app.exit(0),
            _ => (),
        })
        .build(app)?;
    std::thread::spawn(move || {
        let mut previous = None;
        loop {
            let minutes = listener.remaining().map(|s| s.div_ceil(60));
            let label = listener.status(permission(false));
            let count = listener.blocked.load(Relaxed);
            if previous != Some((label, count, minutes)) {
                let label_text = match minutes {
                    Some(m) if m > 0 => format!("Paused · {m} min left"),
                    _ => label.into(),
                };
                let _ = summary.set_text(format!("{label_text} · {count} blocked"));
                let _ = pause.set_text(if listener.paused() {
                    "Resume filtering"
                } else {
                    "Pause filtering"
                });
                previous = Some((label, count, minutes));
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    });
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            let _ = show_settings(app);
        }))
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .arg("--background")
                .build(),
        )
        .plugin(
            tauri_plugin_updater::Builder::new()
                .pubkey(updates::KEY.trim())
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            updates::automatic_updates,
            updates::check_updates,
            updates::install_update,
            status,
            request_access,
            collect_stats,
            set_pause,
            get_settings,
            save_settings,
            launch_at_login
        ])
        .setup(|app| {
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let path = app.path().app_config_dir()?.join("settings.json");
            let settings = Settings::load(&path);
            let listener = Arc::new(Listener::default());
            if let Ok(s) = &settings {
                listener.configure(s);
            }
            app.manage(AppState {
                path,
                settings: Mutex::new(settings),
                listener: listener.clone(),
            });
            setup_menu(app.handle(), listener.clone())?;
            if !std::env::args().any(|arg| arg == "--background") {
                show_settings(app.handle())?;
            }
            listener.start();
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building Unchatter")
        .run(|app, event| match event {
            tauri::RunEvent::ExitRequested {
                code: None, api, ..
            } => api.prevent_exit(),
            tauri::RunEvent::Reopen { .. } => {
                let _ = show_settings(app);
            }
            _ => (),
        });
}
