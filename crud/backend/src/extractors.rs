//! # Extractores personalizados de axum
//!
//! Axum extrae datos de la petición con "extractores" (`Json<T>`, `Path<T>`,
//! `Query<T>`...). Cuando el extractor estándar falla, axum responde con un
//! texto plano en inglés. Para que TODAS las respuestas de error de nuestra API
//! sean JSON coherente, envolvemos esos extractores y traducimos sus rechazos
//! a nuestro `ApiError`.
//!
//! ## Conceptos de Rust
//! - **Tipo genérico `ApiJson<T>`**: es una tupla de un solo campo (newtype)
//!   que envuelve cualquier `T` deserializable.
//! - **Traits `FromRequest` y `FromRequestParts`**: enseñan a axum a construir
//!   un tipo a partir de la petición (cuerpo o cabeceras/ruta).
//! - **`async fn` en traits**: desde Rust 1.75 se puede implementar un método
//!   asíncrono de un trait directamente con `async fn`.
//! - **`#[derive(...)]` no hace falta aquí**: implementamos los traits a mano,
//!   que es lo didáctico en este archivo.

use axum::{
    Json,
    extract::{
        FromRequest, FromRequestParts, Path, Query, Request,
        rejection::{JsonRejection, PathRejection, QueryRejection},
    },
    http::{StatusCode, request::Parts},
};
use serde::de::DeserializeOwned;

use crate::errors::ApiError;

/// Envoltorio de `Json<T>` que devuelve errores JSON propios.
pub struct ApiJson<T>(pub T);

impl<S, T> FromRequest<S> for ApiJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Send,
{
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        // Delegamos en el extractor oficial y solo transformamos el error.
        Json::<T>::from_request(req, state)
            .await
            .map(|Json(valor)| ApiJson(valor))
            .map_err(mapear_rechazo_json)
    }
}

/// Envoltorio de `Path<T>` que devuelve errores JSON propios.
pub struct ApiPath<T>(pub T);

impl<S, T> FromRequestParts<S> for ApiPath<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Send,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        Path::<T>::from_request_parts(parts, state)
            .await
            .map(|Path(valor)| ApiPath(valor))
            .map_err(mapear_rechazo_path)
    }
}

/// Envoltorio de `Query<T>` (parámetros `?limite=10&offset=20`) con errores JSON.
pub struct ApiQuery<T>(pub T);

impl<S, T> FromRequestParts<S> for ApiQuery<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Send,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        Query::<T>::from_request_parts(parts, state)
            .await
            .map(|Query(valor)| ApiQuery(valor))
            .map_err(mapear_rechazo_query)
    }
}

/// Convierte el rechazo de `Json<T>` en nuestro error.
///
/// `JsonRejection::status()` nos dice el código HTTP original (400, 413, 415,
/// 422...) y `body_text()` el detalle técnico del campo que falló.
fn mapear_rechazo_json(rechazo: JsonRejection) -> ApiError {
    let status = rechazo.status();
    let detalle = rechazo.body_text();

    match status {
        StatusCode::UNSUPPORTED_MEDIA_TYPE => ApiError::UnsupportedMediaType(
            "se requiere la cabecera Content-Type: application/json".to_string(),
        ),
        StatusCode::PAYLOAD_TOO_LARGE => ApiError::PayloadTooLarge(
            "el cuerpo de la petición supera el tamaño permitido".to_string(),
        ),
        StatusCode::UNPROCESSABLE_ENTITY => ApiError::Validation {
            campo: "cuerpo",
            mensaje: detalle,
        },
        _ => ApiError::BadRequest(format!("JSON inválido: {detalle}")),
    }
}

fn mapear_rechazo_path(rechazo: PathRejection) -> ApiError {
    ApiError::BadRequest(format!(
        "Parámetro de ruta inválido: {}",
        rechazo.body_text()
    ))
}

fn mapear_rechazo_query(rechazo: QueryRejection) -> ApiError {
    ApiError::BadRequest(format!(
        "Parámetros de consulta inválidos: {}",
        rechazo.body_text()
    ))
}
