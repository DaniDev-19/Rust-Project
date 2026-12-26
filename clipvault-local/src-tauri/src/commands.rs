use std::{
    sync::{MutexGuard, PoisonError},
    time::{SystemTime, UNIX_EPOCH},
};

use rusqlite::Connection;
use tauri::{AppHandle, State};
use uuid::Uuid;

use crate::{
    models::{Snippet, SnippetInput},
    state::AppState,
    storage,
};

fn timestamp() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or_default()
}

fn database(state: &AppState) -> Result<MutexGuard<'_, Connection>, String> {
    state
        .database
        .lock()
        .map_err(|error: PoisonError<MutexGuard<'_, Connection>>| {
            format!("No se pudo bloquear la base de datos: {error}")
        })
}

fn refresh_tray(app: &AppHandle) -> Result<(), String> {
    crate::tray::refresh_menu(app)
        .map_err(|error| format!("No se pudo actualizar la bandeja: {error}"))
}

#[tauri::command]
pub fn list_snippets(state: State<'_, AppState>) -> Result<Vec<Snippet>, String> {
    let connection = database(&state)?;
    storage::list(&connection)
}

#[tauri::command]
pub fn copy_snippet(id: String, state: State<'_, AppState>) -> Result<(), String> {
    let snippet = {
        let connection = database(&state)?;
        storage::find(&connection, &id)?.ok_or_else(|| "Snippet no encontrado.".to_string())?
    };

    let mut clipboard = arboard::Clipboard::new()
        .map_err(|error| format!("No se pudo acceder al portapapeles: {error}"))?;
    clipboard
        .set_text(snippet.content)
        .map_err(|error| format!("No se pudo copiar el contenido: {error}"))
}

#[tauri::command]
pub fn create_snippet(
    input: SnippetInput,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Snippet, String> {
    input.validate()?;
    let (title, content, tag, pinned) = input.normalized();
    let snippet = Snippet {
        id: Uuid::new_v4().to_string(),
        title,
        content,
        tag,
        pinned,
        created_at: timestamp(),
    };

    {
        let connection = database(&state)?;
        storage::insert(&connection, &snippet)?;
    }
    refresh_tray(&app)?;
    Ok(snippet)
}

#[tauri::command]
pub fn update_snippet(
    id: String,
    input: SnippetInput,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Snippet, String> {
    input.validate()?;
    let (title, content, tag, pinned) = input.normalized();

    let updated = {
        let connection = database(&state)?;
        let mut snippet =
            storage::find(&connection, &id)?.ok_or_else(|| "Snippet no encontrado.".to_string())?;
        snippet.title = title;
        snippet.content = content;
        snippet.tag = tag;
        snippet.pinned = pinned;
        storage::update(&connection, &snippet)?;
        snippet
    };

    refresh_tray(&app)?;
    Ok(updated)
}

#[tauri::command]
pub fn duplicate_snippet(
    id: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Snippet, String> {
    let duplicate = {
        let connection = database(&state)?;
        let original =
            storage::find(&connection, &id)?.ok_or_else(|| "Snippet no encontrado.".to_string())?;
        let duplicate = Snippet {
            id: Uuid::new_v4().to_string(),
            title: format!("{} (copia)", original.title),
            content: original.content,
            tag: original.tag,
            pinned: false,
            created_at: timestamp(),
        };
        storage::insert(&connection, &duplicate)?;
        duplicate
    };

    refresh_tray(&app)?;
    Ok(duplicate)
}

#[tauri::command]
pub fn toggle_pinned(
    id: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Snippet, String> {
    let updated = {
        let connection = database(&state)?;
        let mut snippet =
            storage::find(&connection, &id)?.ok_or_else(|| "Snippet no encontrado.".to_string())?;
        snippet.pinned = !snippet.pinned;
        storage::update(&connection, &snippet)?;
        snippet
    };

    refresh_tray(&app)?;
    Ok(updated)
}

#[tauri::command]
pub fn delete_snippet(
    id: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    {
        let connection = database(&state)?;
        storage::delete(&connection, &id)?;
    }
    refresh_tray(&app)?;
    Ok(())
}
