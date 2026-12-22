//! # Handlers (controladores HTTP)
//!
//! Un **handler** es una función `async` que recibe datos extraídos de la
//! petición y devuelve algo que implementa `IntoResponse` (normalmente
//! `Json<T>`, `(StatusCode, Json<T>)` o `Result<T, ApiError>`).
//!
//! Cada submódulo corresponde a un recurso:
//! - `salud`: comprobación de vida (`/health`).
//! - `auth`: registro, login, logout, token CSRF y perfil.
//! - `notas`: CRUD con **sqlx** (SQL explícito).
//! - `productos`: CRUD con **SeaORM** (entidades).
//!
//! ## Extractores que usamos
//! - `State<AppState>`: inyecta el estado compartido (pool, config...).
//! - `ApiJson<T>`: cuerpo JSON validado por serde (rechazos en JSON propio).
//! - `ApiPath<T>`: parámetros de la ruta `{id}` convertidos a `T`.
//! - `ApiQuery<T>`: parámetros de la query string (?limite=&offset=).
//! - `Extension<Claims>`: datos que dejó el middleware JWT en la petición.
//!
//! ## Orden de los extractores
//! Los extractores que leen partes de la petición (`State`, `Path`, `Query`,
//! `Extension`) implementan `FromRequestParts` y pueden ir en cualquier orden,
//! pero el que consume el cuerpo (`ApiJson`) debe ir SIEMPRE al final.

pub mod auth;
pub mod notas;
pub mod productos;
pub mod salud;

use axum::http::Uri;

use crate::errors::ApiError;

/// Fallback para rutas que no existen: devuelve 404 en JSON.
///
/// Devolver `ApiError` directamente funciona porque `ApiError` implementa
/// `IntoResponse`; axum convierte el valor de retorno en respuesta HTTP.
pub async fn ruta_no_encontrada(uri: Uri) -> ApiError {
    ApiError::NotFound(format!("La ruta `{uri}` no existe"))
}

/// Fallback para rutas existentes con un método HTTP no soportado: 405 JSON.
pub async fn metodo_no_permitido() -> ApiError {
    ApiError::MethodNotAllowed("Método HTTP no permitido para esta ruta".to_string())
}
