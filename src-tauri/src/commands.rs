use crate::app_settings::{AppSettings, Settings};
use crate::config_store::ConfigStore;
use crate::credentials;
use crate::models::{ConnectionState, SSHConfigEntry, SSHTunnelConfig};
use crate::port_owner::{self, PortOwner};
use crate::share;
use crate::ssh_config;
use crate::ssh_process::SSHProcessManager;
use crate::updater::{self, UpdateInfo};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{Manager, State};
use uuid::Uuid;

pub struct AppState {
    pub config_store: ConfigStore,
    pub settings: AppSettings,
    pub ssh_manager: Arc<SSHProcessManager>,
    pub ssh_config_entries: std::sync::Mutex<Vec<SSHConfigEntry>>,
}

// --- Tunnel CRUD ---

#[tauri::command]
pub fn list_tunnels(state: State<'_, AppState>) -> Vec<SSHTunnelConfig> {
    state.config_store.list()
}

#[tauri::command]
pub fn add_tunnel(state: State<'_, AppState>, config: SSHTunnelConfig) {
    state.config_store.add(config);
}

#[tauri::command]
pub fn update_tunnel(state: State<'_, AppState>, config: SSHTunnelConfig) {
    state.config_store.update(config);
}

#[tauri::command]
pub fn delete_tunnel(state: State<'_, AppState>, id: Uuid) {
    state.config_store.delete(id);
    let _ = credentials::delete_password(id);
}

// --- Connections ---

#[tauri::command]
pub async fn connect_tunnel(state: State<'_, AppState>, id: Uuid) -> Result<(), String> {
    let config = state.config_store.get(id).ok_or("not found")?;
    state.ssh_manager.clone().connect(config).await
}

#[tauri::command]
pub async fn disconnect_tunnel(state: State<'_, AppState>, id: Uuid) -> Result<(), String> {
    state.ssh_manager.clone().disconnect(id).await;
    Ok(())
}

#[tauri::command]
pub async fn disconnect_all(state: State<'_, AppState>) -> Result<(), String> {
    state.ssh_manager.clone().disconnect_all().await;
    Ok(())
}

#[tauri::command]
pub fn connection_states(state: State<'_, AppState>) -> HashMap<Uuid, ConnectionState> {
    state.ssh_manager.all_states()
}

#[tauri::command]
pub fn tunnel_log(state: State<'_, AppState>, id: Uuid) -> String {
    state.ssh_manager.log(id)
}

#[tauri::command]
pub fn check_port_conflicts(state: State<'_, AppState>, id: Uuid) -> Vec<u16> {
    if let Some(config) = state.config_store.get(id) {
        state.ssh_manager.check_port_conflicts(&config)
    } else {
        Vec::new()
    }
}

#[tauri::command]
pub fn find_port_owners(state: State<'_, AppState>) -> Vec<PortOwner> {
    let configs = state.config_store.list();
    let active_states = state.ssh_manager.all_states();
    // Local ports belonging to tunnels we are already running — don't re-report.
    let own_ports: std::collections::HashSet<u16> = configs
        .iter()
        .filter(|c| active_states.get(&c.id).is_some_and(|s| s.is_active()))
        .flat_map(|c| c.tunnels.iter().map(|t| t.local_port))
        .filter(|p| *p != 0)
        .collect();

    let mut ports: Vec<u16> = configs
        .iter()
        .flat_map(|c| c.tunnels.iter().map(|t| t.local_port))
        .filter(|p| *p != 0 && !own_ports.contains(p))
        .collect();
    ports.sort_unstable();
    ports.dedup();
    port_owner::find_owners(&ports)
}

#[tauri::command]
pub fn kill_process(pid: u32) -> Result<(), String> {
    port_owner::kill_pid(pid).map_err(|e| e.to_string())
}

// --- Credentials ---

#[tauri::command]
pub fn save_password(id: Uuid, password: String) -> Result<(), String> {
    credentials::save_password(id, &password)
}

#[tauri::command]
pub fn has_password(id: Uuid) -> bool {
    credentials::has_password(id)
}

#[tauri::command]
pub fn delete_password(id: Uuid) -> Result<(), String> {
    credentials::delete_password(id)
}

// --- Share ---

#[tauri::command]
pub fn share_encode(config: SSHTunnelConfig) -> String {
    share::encode(&config)
}

#[tauri::command]
pub fn share_cli(config: SSHTunnelConfig) -> String {
    share::build_cli(&config)
}

#[tauri::command]
pub fn share_decode(input: String) -> Option<SSHTunnelConfig> {
    share::decode(&input)
}

// --- SSH Config ---

#[tauri::command]
pub fn ssh_config_list(state: State<'_, AppState>) -> Vec<SSHConfigEntry> {
    let entries = ssh_config::parse_all();
    *state.ssh_config_entries.lock().unwrap() = entries.clone();
    entries
}

#[tauri::command]
pub fn ssh_config_files() -> Vec<String> {
    ssh_config::config_files()
        .into_iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect()
}

#[tauri::command]
pub fn ssh_config_save(state: State<'_, AppState>, entries: Vec<SSHConfigEntry>) {
    let files: std::collections::HashSet<String> =
        entries.iter().map(|e| e.source_file.clone()).collect();
    *state.ssh_config_entries.lock().unwrap() = entries.clone();
    for file in files {
        ssh_config::save_entries_to_file(&entries, &PathBuf::from(&file));
    }
}

// --- Settings ---

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Settings {
    state.settings.get()
}

#[tauri::command]
pub fn set_settings(app: tauri::AppHandle, state: State<'_, AppState>, settings: Settings) {
    state.settings.set(settings);
    crate::tray::update(&app);
    #[cfg(target_os = "macos")]
    if let Ok(menu) = crate::app_menu::build(&app) {
        let _ = app.set_menu(menu);
    }
}

// --- Update ---

#[tauri::command]
pub async fn check_update(app: tauri::AppHandle) -> Result<Option<UpdateInfo>, String> {
    let version = app.package_info().version.to_string();
    updater::check(&version).await
}

#[tauri::command]
pub async fn install_update(app: tauri::AppHandle, download_url: String) -> Result<(), String> {
    updater::install(app, download_url).await
}

// --- Window ---

#[tauri::command]
pub fn show_main_window(app: tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
        let _ = window.unminimize();
    }
}

#[tauri::command]
pub fn hide_main_window(app: tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
}
