use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

use rusqlite::{Connection, OptionalExtension, params};

use crate::models::Snippet;

const DATABASE_FILE: &str = "clipvault.sqlite3";
const LEGACY_JSON_FILE: &str = "clipvault-snippets.json";
const LEGACY_IMPORT_KEY: &str = "legacy_json_imported";

pub fn database_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join(DATABASE_FILE)
}

pub fn legacy_json_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join(LEGACY_JSON_FILE)
}

pub fn initialize(app_data_dir: &Path) -> Result<Connection, String> {
    fs::create_dir_all(app_data_dir)
        .map_err(|error| format!("No se pudo crear el directorio de datos: {error}"))?;

    let connection = Connection::open(database_path(app_data_dir))
        .map_err(|error| format!("No se pudo abrir la base SQLite: {error}"))?;
    connection
        .busy_timeout(Duration::from_secs(5))
        .map_err(|error| format!("No se pudo configurar SQLite: {error}"))?;
    connection
        .pragma_update(None, "foreign_keys", "ON")
        .map_err(|error| format!("No se pudo configurar SQLite: {error}"))?;
    connection
        .pragma_update(None, "journal_mode", "WAL")
        .map_err(|error| format!("No se pudo activar el journal de SQLite: {error}"))?;
    connection
        .pragma_update(None, "synchronous", "FULL")
        .map_err(|error| format!("No se pudo configurar la durabilidad de SQLite: {error}"))?;
    connection
        .execute_batch(
            "
            CREATE TABLE IF NOT EXISTS snippets (
                id TEXT PRIMARY KEY NOT NULL,
                title TEXT NOT NULL,
                content TEXT NOT NULL,
                tag TEXT,
                pinned INTEGER NOT NULL DEFAULT 0 CHECK (pinned IN (0, 1)),
                created_at INTEGER NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_snippets_pinned_created
                ON snippets (pinned DESC, created_at DESC);

            CREATE TABLE IF NOT EXISTS app_metadata (
                key TEXT PRIMARY KEY NOT NULL,
                value TEXT NOT NULL
            );
            ",
        )
        .map_err(|error| format!("No se pudo inicializar el esquema SQLite: {error}"))?;

    import_legacy_json(&connection, app_data_dir)?;
    Ok(connection)
}

fn import_legacy_json(connection: &Connection, app_data_dir: &Path) -> Result<(), String> {
    let already_checked = connection
        .query_row(
            "SELECT value FROM app_metadata WHERE key = ?1",
            [LEGACY_IMPORT_KEY],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .map_err(|error| format!("No se pudo comprobar la migración de datos: {error}"))?;

    if already_checked.is_some() {
        return Ok(());
    }

    let json_path = legacy_json_path(app_data_dir);
    if !json_path.exists() {
        return Ok(());
    }

    let bytes = fs::read(&json_path)
        .map_err(|error| format!("No se pudo leer el JSON anterior: {error}"))?;
    let legacy_snippets = serde_json::from_slice::<Vec<Snippet>>(&bytes).map_err(|error| {
        format!(
            "El JSON anterior {} está dañado; se conservó sin cambios: {error}",
            json_path.display()
        )
    })?;

    let transaction = connection
        .unchecked_transaction()
        .map_err(|error| format!("No se pudo iniciar la migración a SQLite: {error}"))?;

    for snippet in &legacy_snippets {
        insert(&transaction, snippet)?;
    }

    transaction
        .execute(
            "INSERT INTO app_metadata (key, value) VALUES (?1, ?2)",
            params![LEGACY_IMPORT_KEY, "completed"],
        )
        .map_err(|error| format!("No se pudo registrar la migración a SQLite: {error}"))?;
    transaction
        .commit()
        .map_err(|error| format!("No se pudo completar la migración a SQLite: {error}"))?;

    Ok(())
}

pub fn list(connection: &Connection) -> Result<Vec<Snippet>, String> {
    let mut statement = connection
        .prepare(
            "SELECT id, title, content, tag, pinned, created_at
             FROM snippets
             ORDER BY created_at DESC, rowid DESC",
        )
        .map_err(|error| format!("No se pudieron consultar los snippets: {error}"))?;

    let rows = statement
        .query_map([], row_to_snippet)
        .map_err(|error| format!("No se pudieron consultar los snippets: {error}"))?;

    rows.map(|row| row.map_err(|error| format!("No se pudo leer un snippet: {error}")))
        .collect()
}

pub fn find(connection: &Connection, id: &str) -> Result<Option<Snippet>, String> {
    connection
        .query_row(
            "SELECT id, title, content, tag, pinned, created_at
             FROM snippets WHERE id = ?1",
            [id],
            row_to_snippet,
        )
        .optional()
        .map_err(|error| format!("No se pudo consultar el snippet: {error}"))
}

pub fn insert(connection: &Connection, snippet: &Snippet) -> Result<(), String> {
    connection
        .execute(
            "INSERT INTO snippets (id, title, content, tag, pinned, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                snippet.id,
                snippet.title,
                snippet.content,
                snippet.tag,
                snippet.pinned,
                snippet.created_at
            ],
        )
        .map_err(|error| format!("No se pudo guardar el snippet en SQLite: {error}"))?;
    Ok(())
}

pub fn update(connection: &Connection, snippet: &Snippet) -> Result<(), String> {
    let changed = connection
        .execute(
            "UPDATE snippets
             SET title = ?2, content = ?3, tag = ?4, pinned = ?5
             WHERE id = ?1",
            params![
                snippet.id,
                snippet.title,
                snippet.content,
                snippet.tag,
                snippet.pinned
            ],
        )
        .map_err(|error| format!("No se pudo actualizar el snippet en SQLite: {error}"))?;

    if changed == 0 {
        return Err("Snippet no encontrado.".into());
    }
    Ok(())
}

pub fn delete(connection: &Connection, id: &str) -> Result<(), String> {
    let deleted = connection
        .execute("DELETE FROM snippets WHERE id = ?1", [id])
        .map_err(|error| format!("No se pudo eliminar el snippet de SQLite: {error}"))?;

    if deleted == 0 {
        return Err("Snippet no encontrado.".into());
    }
    Ok(())
}

fn row_to_snippet(row: &rusqlite::Row<'_>) -> rusqlite::Result<Snippet> {
    Ok(Snippet {
        id: row.get(0)?,
        title: row.get(1)?,
        content: row.get(2)?,
        tag: row.get(3)?,
        pinned: row.get(4)?,
        created_at: row.get(5)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snippet(id: &str) -> Snippet {
        Snippet {
            id: id.into(),
            title: "Título".into(),
            content: "Contenido".into(),
            tag: Some("rust".into()),
            pinned: false,
            created_at: 1,
        }
    }

    #[test]
    fn initializes_database_and_supports_crud() {
        let directory = tempfile::tempdir().unwrap();
        let connection = initialize(directory.path()).unwrap();
        let item = snippet("1");

        insert(&connection, &item).unwrap();
        assert_eq!(find(&connection, "1").unwrap(), Some(item.clone()));
        assert_eq!(list(&connection).unwrap(), vec![item]);
        delete(&connection, "1").unwrap();
        assert!(list(&connection).unwrap().is_empty());
        assert!(database_path(directory.path()).exists());
    }

    #[test]
    fn imports_existing_json_once_and_keeps_it_as_backup() {
        let directory = tempfile::tempdir().unwrap();
        let legacy = vec![snippet("legacy-1")];
        fs::write(
            legacy_json_path(directory.path()),
            serde_json::to_vec(&legacy).unwrap(),
        )
        .unwrap();

        let connection = initialize(directory.path()).unwrap();
        assert_eq!(list(&connection).unwrap(), legacy);
        assert!(legacy_json_path(directory.path()).exists());
        drop(connection);

        let connection = Connection::open(database_path(directory.path())).unwrap();
        insert(&connection, &snippet("new-2")).unwrap();
        drop(connection);

        let reopened = initialize(directory.path()).unwrap();
        assert_eq!(list(&reopened).unwrap().len(), 2);
    }

    #[test]
    fn corrupt_legacy_json_is_reported_without_overwriting_it() {
        let directory = tempfile::tempdir().unwrap();
        let legacy_path = legacy_json_path(directory.path());
        fs::write(&legacy_path, b"{invalid").unwrap();

        let error = initialize(directory.path()).unwrap_err();

        assert!(error.contains("está dañado"));
        assert_eq!(fs::read(legacy_path).unwrap(), b"{invalid");
    }
}
