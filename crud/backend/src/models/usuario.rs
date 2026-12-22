//! # Modelos de usuario y autenticación
//!
//! ## Regla de oro: el hash de la contraseña NUNCA sale de la API
//! Por eso hay dos tipos distintos:
//! - [`CredencialesUsuario`]: lo que se lee de la BD en el login (incluye
//!   `password_hash`). No implementa `Serialize`.
//! - [`UsuarioPublico`]: lo que se devuelve al cliente (sin `password_hash`).
//!   Se serializa a JSON con `#[derive(Serialize)]`.
//!
//! ## Conceptos de Rust
//! - **`FromRow`** (sqlx): convierte una fila de PostgreSQL en la struct.
//! - **`Serialize` / `Deserialize`** (serde): a JSON y desde JSON.
//! - **`DateTime<Utc>`** (chrono): fechas con zona horaria UTC; serde las
//!   escribe en formato ISO-8601 (`2026-12-21T18:30:00Z`).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Datos para comprobar credenciales y construir la respuesta de sesión.
#[derive(Debug, Clone, FromRow)]
pub struct CredencialesUsuario {
    pub id: i64,
    pub nombre: String,
    pub email: String,
    /// Cadena PHC de Argon2. Nunca se serializa ni se devuelve.
    pub password_hash: String,
    pub creado_en: DateTime<Utc>,
    pub actualizado_en: DateTime<Utc>,
}

impl CredencialesUsuario {
    /// Devuelve la versión pública (sin `password_hash`).
    pub fn usuario_publico(&self) -> UsuarioPublico {
        UsuarioPublico {
            id: self.id,
            nombre: self.nombre.clone(),
            email: self.email.clone(),
            creado_en: self.creado_en,
            actualizado_en: self.actualizado_en,
        }
    }
}

/// Usuario tal como lo ve el cliente (sin el hash de la contraseña).
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct UsuarioPublico {
    pub id: i64,
    pub nombre: String,
    pub email: String,
    pub creado_en: DateTime<Utc>,
    pub actualizado_en: DateTime<Utc>,
}

/// Cuerpo esperado en `POST /auth/registro`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrearUsuario {
    pub nombre: String,
    pub email: String,
    pub password: String,
}

/// Cuerpo esperado en `POST /auth/login`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoginUsuario {
    pub email: String,
    pub password: String,
}

/// Respuesta de `POST /auth/login` y `POST /auth/registro`.
///
/// El JWT viaja SOLO en la cookie HttpOnly; aquí se devuelven el usuario, la
/// expiración (para la UI) y el token CSRF (para enviarlo en `X-CSRF-Token`).
#[derive(Debug, Serialize)]
pub struct RespuestaSesion {
    pub usuario: UsuarioPublico,
    /// Momento en que la sesión deja de ser válida (UTC).
    pub expira_en: DateTime<Utc>,
    /// Token que el cliente debe enviar en la cabecera `X-CSRF-Token`.
    pub csrf_token: String,
}

/// Respuesta de `GET /auth/csrf`.
#[derive(Debug, Serialize)]
pub struct RespuestaCsrf {
    pub csrf_token: String,
}
