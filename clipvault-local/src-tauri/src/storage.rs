use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

use crate::models::Snippet;

const DATA_FILE: &str = "clipvault-snippets.json";

pub fn data_file_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join(DATA_FILE)
}

pub fn load(app_data_dir: &Path) -> Result<Vec<Snippet>, String> {
    fs::create_dir_all(app_data_dir)
        .map_err(|error| format!("No se pudo crear el directorio de datos: {error}"))?;

    let path = data_file_path(app_data_dir);
    if !path.exists() {
        return Ok(Vec::new());
    }

    let bytes =
        fs::read(&path).map_err(|error| format!("No se pudo leer el archivo de datos: {error}"))?;
    serde_json::from_slice(&bytes).map_err(|error| {
        format!("El archivo de datos esta dañado o tiene un formato antiguo: {error}")
    })
}

pub fn save(app_data_dir: &Path, snippets: &[Snippet]) -> Result<(), String> {
    fs::create_dir_all(app_data_dir)
        .map_err(|error| format!("No se pudo crear el directorio de datos: {error}"))?;

    let json = serde_json::to_vec_pretty(snippets)
        .map_err(|error| format!("No se pudo serializar los snippets: {error}"))?;
    let destination = data_file_path(app_data_dir);

    let mut temporary = tempfile::NamedTempFile::new_in(app_data_dir)
        .map_err(|error| format!("No se pudo crear el archivo temporal: {error}"))?;
    temporary
        .write_all(&json)
        .map_err(|error| format!("No se pudo escribir el archivo temporal: {error}"))?;
    temporary
        .as_file_mut()
        .sync_all()
        .map_err(|error| format!("No se pudo sincronizar el archivo temporal: {error}"))?;

    temporary
        .persist(&destination)
        .map_err(|error| format!("No se pudo reemplazar el archivo de datos: {error}"))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Snippet;

    fn snippet(id: &str) -> Snippet {
        Snippet {
            id: id.into(),
            title: "Titulo".into(),
            content: "Contenido".into(),
            tag: Some("rust".into()),
            pinned: false,
            created_at: 1,
        }
    }

    #[test]
    fn missing_file_starts_empty() {
        let directory = tempfile::tempdir().unwrap();
        assert!(load(directory.path()).unwrap().is_empty());
    }

    #[test]
    fn save_and_load_round_trip() {
        let directory = tempfile::tempdir().unwrap();
        let snippets = vec![snippet("1")];

        save(directory.path(), &snippets).unwrap();

        assert_eq!(load(directory.path()).unwrap(), snippets);
        assert!(data_file_path(directory.path()).exists());
    }
}
