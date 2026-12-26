use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Manager, State};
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

fn persist(app: &AppHandle, state: &AppState) -> Result<(), String> {
    let snippets = state
        .snippets
        .read()
        .map_err(|_| "No se pudo bloquear la lista de snippets.".to_string())?;
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("No se pudo obtener app_data_dir: {error}"))?;
    storage::save(&data_dir, &snippets)
}

#[tauri::command]
pub fn list_snippets(state: State<'_, AppState>) -> Result<Vec<Snippet>, String> {
    state
        .snippets
        .read()
        .map(|snippets| snippets.clone())
        .map_err(|_| "No se pudo leer la lista de snippets.".into())
}

#[tauri::command]
pub fn copy_snippet(id: String, state: State<'_, AppState>) -> Result<(), String> {
    let content = {
        let snippets = state
            .snippets
            .read()
            .map_err(|_| "No se pudo leer la lista de snippets.".to_string())?;
        snippets
            .iter()
            .find(|snippet| snippet.id == id)
            .map(|snippet| snippet.content.clone())
            .ok_or_else(|| "Snippet no encontrado.".to_string())?
    };

    let mut clipboard = arboard::Clipboard::new()
        .map_err(|error| format!("No se pudo acceder al portapapeles: {error}"))?;
    clipboard
        .set_text(content)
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
        let mut snippets = state
            .snippets
            .write()
            .map_err(|_| "No se pudo actualizar la lista de snippets.".to_string())?;
        snippets.insert(0, snippet.clone());
    }
    persist(&app, &state)?;
    crate::tray::refresh_menu(&app)
        .map_err(|error| format!("No se pudo actualizar la bandeja: {error}"))?;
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
        let mut snippets = state
            .snippets
            .write()
            .map_err(|_| "No se pudo actualizar la lista de snippets.".to_string())?;
        let snippet = snippets
            .iter_mut()
            .find(|snippet| snippet.id == id)
            .ok_or_else(|| "Snippet no encontrado.".to_string())?;
        snippet.title = title;
        snippet.content = content;
        snippet.tag = tag;
        snippet.pinned = pinned;
        snippet.clone()
    };

    persist(&app, &state)?;
    crate::tray::refresh_menu(&app)
        .map_err(|error| format!("No se pudo actualizar la bandeja: {error}"))?;
    Ok(updated)
}

#[tauri::command]
pub fn duplicate_snippet(
    id: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Snippet, String> {
    let duplicate = {
        let mut snippets = state
            .snippets
            .write()
            .map_err(|_| "No se pudo actualizar la lista de snippets.".to_string())?;
        let original = snippets
            .iter()
            .find(|snippet| snippet.id == id)
            .ok_or_else(|| "Snippet no encontrado.".to_string())?;

        let duplicate = Snippet {
            id: Uuid::new_v4().to_string(),
            title: format!("{} (copia)", original.title),
            content: original.content.clone(),
            tag: original.tag.clone(),
            pinned: false,
            created_at: timestamp(),
        };
        snippets.insert(0, duplicate.clone());
        duplicate
    };

    persist(&app, &state)?;
    crate::tray::refresh_menu(&app)
        .map_err(|error| format!("No se pudo actualizar la bandeja: {error}"))?;
    Ok(duplicate)
}

#[tauri::command]
pub fn toggle_pinned(
    id: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Snippet, String> {
    let updated = {
        let mut snippets = state
            .snippets
            .write()
            .map_err(|_| "No se pudo actualizar la lista de snippets.".to_string())?;
        let snippet = snippets
            .iter_mut()
            .find(|snippet| snippet.id == id)
            .ok_or_else(|| "Snippet no encontrado.".to_string())?;
        snippet.pinned = !snippet.pinned;
        snippet.clone()
    };

    persist(&app, &state)?;
    crate::tray::refresh_menu(&app)
        .map_err(|error| format!("No se pudo actualizar la bandeja: {error}"))?;
    Ok(updated)
}

#[tauri::command]
pub fn delete_snippet(
    id: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    {
        let mut snippets = state
            .snippets
            .write()
            .map_err(|_| "No se pudo actualizar la lista de snippets.".to_string())?;
        let position = snippets
            .iter()
            .position(|snippet| snippet.id == id)
            .ok_or_else(|| "Snippet no encontrado.".to_string())?;
        snippets.remove(position);
    }

    persist(&app, &state)?;
    crate::tray::refresh_menu(&app)
        .map_err(|error| format!("No se pudo actualizar la bandeja: {error}"))?;
    Ok(())
}
