use crate::commands::AppState;
use crate::i18n::{resolve_lang, tr};
use crate::models::ConnectionState;
use tauri::image::Image;
use tauri::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Runtime};

const TRAY_OFF_SVG: &str = include_str!("../icons/tray-off.svg");
const TRAY_ON_SVG: &str = include_str!("../icons/tray-on.svg");

fn rasterize_white(svg: &str, size: u32) -> Option<Image<'static>> {
    let tree = resvg::usvg::Tree::from_str(svg, &resvg::usvg::Options::default()).ok()?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size)?;
    let tree_size = tree.size();
    let scale_x = size as f32 / tree_size.width();
    let scale_y = size as f32 / tree_size.height();
    let scale = scale_x.min(scale_y);
    let ox = (size as f32 - tree_size.width() * scale) / 2.0;
    let oy = (size as f32 - tree_size.height() * scale) / 2.0;
    let transform = resvg::tiny_skia::Transform::from_row(scale, 0.0, 0.0, scale, ox, oy);
    resvg::render(&tree, transform, &mut pixmap.as_mut());

    let mut rgba = pixmap.take();
    for chunk in rgba.chunks_mut(4) {
        if chunk[3] > 0 {
            chunk[0] = 255;
            chunk[1] = 255;
            chunk[2] = 255;
        }
    }
    Some(Image::new_owned(rgba, size, size))
}

pub fn update<R: Runtime>(app: &AppHandle<R>) {
    let Some(tray) = app.tray_by_id("main") else {
        return;
    };
    let state = app.state::<AppState>();
    let states = state.ssh_manager.all_states();
    let any_active = states.values().any(|s| s.is_active());
    let svg = if any_active { TRAY_ON_SVG } else { TRAY_OFF_SVG };
    if let Some(img) = rasterize_white(svg, 44) {
        let _ = tray.set_icon(Some(img));
    }
    if let Ok(menu) = build_menu(app) {
        let _ = tray.set_menu(Some(menu));
    }
}

pub fn create<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let menu = build_menu(app)?;
    let icon = rasterize_white(TRAY_OFF_SVG, 44)
        .unwrap_or_else(|| app.default_window_icon().unwrap().clone());

    let _tray = TrayIconBuilder::with_id("main")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .icon(icon)
        .icon_as_template(false)
        .on_menu_event(on_menu_event)
        .on_tray_icon_event(on_tray_event)
        .build(app)?;

    Ok(())
}

fn build_menu<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    let state = app.state::<AppState>();
    let configs = state.config_store.list();
    let states = state.ssh_manager.all_states();
    let lang = resolve_lang(&state.settings.get().language);
    let any_active = configs
        .iter()
        .any(|c| states.get(&c.id).is_some_and(|s| s.is_active()));

    let menu = Menu::new(app)?;

    if configs.is_empty() {
        let item = MenuItem::with_id(
            app,
            "noop",
            tr(lang, "No tunnels configured"),
            false,
            None::<&str>,
        )?;
        menu.append(&item)?;
    } else {
        for config in &configs {
            let s = states.get(&config.id).cloned().unwrap_or(ConnectionState::Disconnected);
            let marker = match s {
                ConnectionState::Connected => "●",
                ConnectionState::Connecting => "◐",
                ConnectionState::Error(_) => "✖",
                ConnectionState::Disconnected => "○",
            };
            let name = if config.name.is_empty() {
                config.host.clone()
            } else {
                config.name.clone()
            };
            let label = format!("{}  {}", marker, name);
            let id = format!("toggle:{}", config.id);
            let item = MenuItem::with_id(app, &id, &label, true, None::<&str>)?;
            menu.append(&item)?;
        }
    }

    menu.append(&PredefinedMenuItem::separator(app)?)?;

    let open_item = MenuItem::with_id(app, "open", tr(lang, "Open Manager..."), true, Some("Cmd+M"))?;
    menu.append(&open_item)?;

    menu.append(&PredefinedMenuItem::separator(app)?)?;

    let reconnect_item = MenuItem::with_id(
        app,
        "reconnect_all",
        tr(lang, "Reconnect All"),
        any_active,
        None::<&str>,
    )?;
    let disconnect_item = MenuItem::with_id(
        app,
        "disconnect_all",
        tr(lang, "Disconnect All"),
        any_active,
        None::<&str>,
    )?;
    menu.append(&reconnect_item)?;
    menu.append(&disconnect_item)?;

    menu.append(&PredefinedMenuItem::separator(app)?)?;

    let updates_item = MenuItem::with_id(
        app,
        "check_updates",
        tr(lang, "Check for Updates..."),
        true,
        None::<&str>,
    )?;
    let settings_item =
        MenuItem::with_id(app, "settings", tr(lang, "Settings..."), true, Some("Cmd+,"))?;
    let quit_item = MenuItem::with_id(app, "quit", tr(lang, "Quit"), true, Some("Cmd+Q"))?;
    menu.append(&updates_item)?;
    menu.append(&settings_item)?;
    menu.append(&quit_item)?;

    Ok(menu)
}

fn on_menu_event<R: Runtime>(app: &AppHandle<R>, event: MenuEvent) {
    let id = event.id.as_ref();
    match id {
        "open" => show_window(app),
        "settings" => {
            show_window(app);
            let _ = app.emit("open-settings", ());
        }
        "check_updates" => {
            show_window(app);
            let _ = app.emit("open-check-updates", ());
        }
        "quit" => {
            let state = app.state::<AppState>();
            let manager = state.ssh_manager.clone();
            tauri::async_runtime::block_on(async move {
                manager.disconnect_all().await;
            });
            app.exit(0);
        }
        "disconnect_all" => {
            let state = app.state::<AppState>();
            let manager = state.ssh_manager.clone();
            tauri::async_runtime::spawn(async move {
                manager.disconnect_all().await;
            });
        }
        "reconnect_all" => {
            let state = app.state::<AppState>();
            let manager = state.ssh_manager.clone();
            let configs = state.config_store.list();
            tauri::async_runtime::spawn(async move {
                manager.clone().reconnect_all(configs).await;
            });
        }
        id if id.starts_with("toggle:") => {
            if let Ok(uuid) = uuid::Uuid::parse_str(&id["toggle:".len()..]) {
                let state = app.state::<AppState>();
                let manager = state.ssh_manager.clone();
                let config = state.config_store.get(uuid);
                let is_active = manager.state(uuid).is_active();
                tauri::async_runtime::spawn(async move {
                    if is_active {
                        manager.disconnect(uuid).await;
                    } else if let Some(c) = config {
                        let _ = manager.connect(c).await;
                    }
                });
            }
        }
        _ => {}
    }
}

fn on_tray_event<R: Runtime>(tray: &tauri::tray::TrayIcon<R>, event: TrayIconEvent) {
    if let TrayIconEvent::Click {
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
        ..
    } = event
    {
        show_window(tray.app_handle());
    }
}

fn show_window<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
        let _ = window.unminimize();
    }
}
