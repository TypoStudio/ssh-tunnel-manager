mod app_menu;
mod app_settings;
mod commands;
mod config_store;
mod credentials;
mod i18n;
mod models;
mod port_owner;
mod share;
mod ssh_config;
mod ssh_process;
mod tray;
mod updater;

use app_settings::AppSettings;
use commands::AppState;
use config_store::ConfigStore;
use ssh_process::SSHProcessManager;
use std::sync::Arc;
use tauri::{Emitter, Manager};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_shell::init())
        .on_menu_event(|app, event| {
            if event.id.as_ref() == "app:settings" {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
                let _ = app.emit("open-settings", ());
            }
        })
        .setup(|app| {
            let handle = app.handle().clone();
            let state = AppState {
                config_store: ConfigStore::new(),
                settings: AppSettings::new(),
                ssh_manager: Arc::new(SSHProcessManager::new(handle.clone())),
                ssh_config_entries: std::sync::Mutex::new(Vec::new()),
            };
            app.manage(state);

            tray::create(&handle)?;

            #[cfg(target_os = "macos")]
            if let Ok(menu) = app_menu::build(&handle) {
                let _ = app.set_menu(menu);
            }

            // Adopt existing ssh processes from a previous (crashed) session
            let state = app.state::<AppState>();
            let all_configs = state.config_store.list();
            state.ssh_manager.adopt_existing(&all_configs);

            // Auto-connect tunnels on launch + show window unless openManagerOnLaunch is false
            let settings = state.settings.get();
            let manager = state.ssh_manager.clone();
            let auto_configs: Vec<_> = all_configs
                .iter()
                .filter(|c| c.auto_connect && !manager.state(c.id).is_active())
                .cloned()
                .collect();
            tauri::async_runtime::spawn(async move {
                for config in auto_configs {
                    let _ = manager.clone().connect(config).await;
                }
            });

            if settings.open_manager_on_launch {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }

            // Auto update check
            if settings.auto_check_for_updates {
                let app_handle = handle.clone();
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(std::time::Duration::from_secs(3)).await;
                    let version = app_handle.package_info().version.to_string();
                    if let Ok(Some(info)) = updater::check(&version).await {
                        let _ = app_handle.emit("update-available", info);
                    }
                });
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let _ = window.hide();
                api.prevent_close();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_tunnels,
            commands::add_tunnel,
            commands::update_tunnel,
            commands::delete_tunnel,
            commands::connect_tunnel,
            commands::disconnect_tunnel,
            commands::disconnect_all,
            commands::connection_states,
            commands::tunnel_log,
            commands::check_port_conflicts,
            commands::find_port_owners,
            commands::kill_process,
            commands::save_password,
            commands::has_password,
            commands::delete_password,
            commands::share_encode,
            commands::share_cli,
            commands::share_decode,
            commands::ssh_config_list,
            commands::ssh_config_files,
            commands::ssh_config_save,
            commands::get_settings,
            commands::set_settings,
            commands::check_update,
            commands::install_update,
            commands::show_main_window,
            commands::hide_main_window,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
