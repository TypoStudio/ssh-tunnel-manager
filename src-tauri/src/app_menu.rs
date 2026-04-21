use crate::i18n::{resolve_lang, tr};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Runtime};

pub fn build<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    let lang = {
        let state = tauri::Manager::state::<crate::commands::AppState>(app);
        resolve_lang(&state.settings.get().language)
    };
    let app_name = app.package_info().name.clone();

    let about_label = format!("{} {}", app_name, tr(lang, "About"));
    let hide_label = format!("{} {}", app_name, tr(lang, "Hide"));
    let quit_label = format!("{} {}", app_name, tr(lang, "Quit"));

    let settings_item = MenuItem::with_id(
        app,
        "app:settings",
        format!("{}...", tr(lang, "Settings")),
        true,
        Some("Cmd+,"),
    )?;

    let app_submenu = Submenu::with_items(
        app,
        &app_name,
        true,
        &[
            &PredefinedMenuItem::about(app, Some(&about_label), None)?,
            &PredefinedMenuItem::separator(app)?,
            &settings_item,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::services(app, Some(tr(lang, "Services")))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::hide(app, Some(&hide_label))?,
            &PredefinedMenuItem::hide_others(app, Some(tr(lang, "Hide Others")))?,
            &PredefinedMenuItem::show_all(app, Some(tr(lang, "Show All")))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::quit(app, Some(&quit_label))?,
        ],
    )?;

    let edit_submenu = Submenu::with_items(
        app,
        tr(lang, "Edit"),
        true,
        &[
            &PredefinedMenuItem::undo(app, Some(tr(lang, "Undo")))?,
            &PredefinedMenuItem::redo(app, Some(tr(lang, "Redo")))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, Some(tr(lang, "Cut")))?,
            &PredefinedMenuItem::copy(app, Some(tr(lang, "Copy")))?,
            &PredefinedMenuItem::paste(app, Some(tr(lang, "Paste")))?,
            &PredefinedMenuItem::select_all(app, Some(tr(lang, "Select All")))?,
        ],
    )?;

    let window_submenu = Submenu::with_items(
        app,
        tr(lang, "Window"),
        true,
        &[
            &PredefinedMenuItem::minimize(app, Some(tr(lang, "Minimize")))?,
            &PredefinedMenuItem::maximize(app, Some(tr(lang, "Maximize")))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::close_window(app, Some(tr(lang, "Close")))?,
        ],
    )?;

    let menu = Menu::with_items(app, &[&app_submenu, &edit_submenu, &window_submenu])?;
    Ok(menu)
}
