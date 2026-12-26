mod commands;
mod models;
mod state;
mod storage;
mod tray;
mod updater;

use tauri::{Manager, WindowEvent};

use crate::state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .manage(AppState::empty())
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir()?;
            let snippets = storage::load(&app_data_dir)?;
            app.state::<AppState>()
                .snippets
                .write()
                .map_err(|_| "No se pudo inicializar el estado de la aplicacion.")?
                .extend(snippets);
            tray::setup(app.handle())?;

            if let Some(window) = app.get_webview_window("main") {
                let window_to_hide = window.clone();
                window.on_window_event(move |event| {
                    if let WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = window_to_hide.hide();
                    }
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_snippets,
            commands::copy_snippet,
            commands::create_snippet,
            commands::update_snippet,
            commands::duplicate_snippet,
            commands::toggle_pinned,
            commands::delete_snippet,
            updater::is_appimage
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
