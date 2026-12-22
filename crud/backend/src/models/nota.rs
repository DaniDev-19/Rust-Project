//! # Modelo de notas (sqlx, SQL explícito)
//!
//! Las notas se manejan con SQL crudo mediante `sqlx`. `sqlx::query_as::<_, Nota>`
//! convierte cada fila de PostgreSQL en una struct `Nota` gracias al trait
//! `FromRow` (que genera `#[derive(FromRow)]`): cada campo de la struct se
//! corresponde por nombre con una columna del `SELECT ... RETURNING`.
//!
//! ## Conceptos de Rust
//! - **Structs separadas por responsabilidad**:
//!   - `Nota`: lo que se devuelve al cliente (incluye `id` y fechas).
//!   - `CrearNota`: lo que el cliente envía en `POST /notas`.
//!   - `ActualizarNota`: lo que el cliente envía en `PATCH /notas/{id}`; todos
//!     los campos son `Option<T>` porque puede mandar solo los que cambia.
//! - **`#[serde(default)]`**: si el cliente no envía `contenido`, se usa el
//!   valor por defecto de `String` (`""`).
//! - **`#[serde(deny_unknown_fields)]`**: rechaza campos desconocidos del JSON
//!   (detecta errores de tipeo como `archivado` en lugar de `archivada`).
//! - **`DateTime<Utc>`** (chrono): tipo con zona horaria UTC que `sqlx` mapea
//!   desde `TIMESTAMPTZ`.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Una fila de la tabla `notas`.
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Nota {
    pub id: i64,
    pub titulo: String,
    pub contenido: String,
    pub archivada: bool,
    pub creado_en: DateTime<Utc>,
    pub actualizado_en: DateTime<Utc>,
}

/// Cuerpo esperado en `POST /notas`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrearNota {
    pub titulo: String,
    /// Opcional en el JSON; si falta se usa `""`.
    #[serde(default)]
    pub contenido: String,
}

/// Cuerpo esperado en `PATCH /notas/{id}`.
///
/// Cada campo es `Option<T>`: `None` significa "no lo cambies". En el handler
/// se usa `Option` + `SQL COALESCE` para hacer actualizaciones parciales.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActualizarNota {
    pub titulo: Option<String>,
    pub contenido: Option<String>,
    pub archivada: Option<bool>,
}
