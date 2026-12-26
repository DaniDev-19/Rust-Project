use arboard::Clipboard;
use std::io;
use tauri::{
    AppHandle, Manager,
    menu::{MenuBuilder, MenuEvent},
    tray::{TrayIconBuilder, TrayIconEvent},
};

use crate::{state::AppState, storage};

pub fn build_menu(app: &AppHandle) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    let state = app.state::<AppState>();
    let connection = state
        .database
        .lock()
        .map_err(|error| io::Error::other(format!("No se pudo bloquear SQLite: {error}")))?;
    let snippets = storage::list(&connection).map_err(io::Error::other)?;
    drop(connection);

    let mut builder = MenuBuilder::new(app)
        .text("show", "Abrir ClipVault")
        .separator();

    let pinned: Vec<_> = snippets
        .iter()
        .filter(|snippet| snippet.pinned)
        .take(8)
        .collect();

    if pinned.is_empty() {
        builder = builder.text("no-pinned", "No hay snippets fijados");
    } else {
        for snippet in pinned {
            let text = if snippet.title.chars().count() > 45 {
                format!("{}...", snippet.title.chars().take(42).collect::<String>())
            } else {
                snippet.title.clone()
            };
            builder = builder.text(format!("copy:{}", snippet.id), text);
        }
    }

    builder.separator().text("quit", "Salir").build()
}

pub fn setup(app: &AppHandle) -> tauri::Result<()> {
    let menu = build_menu(app)?;
    let icon = app.default_window_icon().cloned();

    let mut tray_builder = TrayIconBuilder::with_id("clipvault-tray")
        .menu(&menu)
        .tooltip("ClipVault Local")
        .show_menu_on_left_click(true);

    if let Some(icon) = icon {
        tray_builder = tray_builder.icon(icon);
    }

    let tray = tray_builder.build(app)?;

    tray.on_menu_event(|app, event| handle_menu_event(app, event));
    tray.on_tray_icon_event(|tray, event| {
        if let TrayIconEvent::Click { .. } = event {
            if let Some(window) = tray.app_handle().get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }
    });

    Ok(())
}

pub fn refresh_menu(app: &AppHandle) -> tauri::Result<()> {
    let menu = build_menu(app)?;
    if let Some(tray) = app.tray_by_id("clipvault-tray") {
        tray.set_menu(Some(menu))?;
    }
    Ok(())
}

fn handle_menu_event(app: &AppHandle, event: MenuEvent) {
    match event.id().as_ref() {
        "show" => {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }
        "quit" => app.exit(0),
        id if id.starts_with("copy:") => {
            let snippet_id = id.trim_start_matches("copy:");
            let state = app.state::<AppState>();
            if let Ok(connection) = state.database.lock() {
                if let Ok(Some(snippet)) = storage::find(&connection, snippet_id) {
                    match Clipboard::new() {
                        Ok(mut clipboard) => {
                            let _ = clipboard.set_text(snippet.content.clone());
                        }
                        Err(_) => {}
                    }
                }
            }
        }
        _ => {}
    }
}
