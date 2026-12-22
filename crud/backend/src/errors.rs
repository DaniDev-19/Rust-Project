//! # Errores de la API
//!
//! Centraliza todos los errores HTTP en un único enum `ApiError`.
//!
//! ## ¿Por qué un enum de errores?
//! Todos los handlers devuelven `Result<T, ApiError>`. Axum sabe convertir
//! `ApiError` en una respuesta HTTP gracias al trait `IntoResponse`, que
//! implementamos más abajo. Así:
//! - Las respuestas de error son siempre JSON con la misma forma:
//!   `{ "codigo": "...", "mensaje": "...", "campo": "..." }`.
//! - Los detalles internos (errores de PostgreSQL, SQL, etc.) se registran con
//!   `tracing` pero NUNCA se envían al cliente (evita filtrar información).
//! - Los errores de restricciones de la base de datos se traducen a códigos
//!   HTTP correctos (409 conflicto, 422 validación...).
//!
//! ## Conceptos de Rust
//! - **Enum con datos**: cada variante puede llevar información distinta.
//! - **`match` exhaustivo**: el compilador exige cubrir todas las variantes.
//! - **Traits**: `IntoResponse` convierte nuestro tipo en `Response` de axum.
//! - **`impl From<...>`**: convierte errores de librerías (sqlx, SeaORM) al
//!   nuestro con el operador `?`.

use axum::{
    Json,
    http::{HeaderValue, StatusCode, header::RETRY_AFTER},
    response::{IntoResponse, Response},
};
use serde::Serialize;

/// Cuerpo JSON común para todas las respuestas de error.
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    /// Código estable y legible para que el frontend distinga el error.
    pub codigo: &'static str,
    /// Mensaje pensado para una persona.
    pub mensaje: String,
    /// Campo que falló (solo en errores de validación).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub campo: Option<&'static str>,
}

/// Error HTTP de la aplicación.
#[derive(Debug)]
pub enum ApiError {
    /// 400: petición mal formada (JSON inválido, parámetro no convertible...).
    BadRequest(String),
    /// 422: el JSON es válido pero un campo no cumple las reglas de negocio.
    Validation {
        campo: &'static str,
        mensaje: String,
    },
    /// 401: falta token, token inválido/expirado o credenciales incorrectas.
    Unauthorized(String),
    /// 403: falta el token CSRF o no coincide con la cookie.
    CsrfInvalido(String),
    /// 404: recurso no encontrado.
    NotFound(String),
    /// 409: conflicto con el estado actual (por ejemplo, email o SKU duplicado).
    Conflict(String),
    /// 413: el cuerpo supera el tamaño máximo permitido.
    PayloadTooLarge(String),
    /// 415: `Content-Type` no soportado (se espera `application/json`).
    UnsupportedMediaType(String),
    /// 405: la ruta existe pero no acepta ese método HTTP.
    MethodNotAllowed(String),
    /// 429: demasiadas peticiones; incluye segundos de espera sugeridos.
    TooManyRequests(u64),
    /// 500: error interno. El texto es solo para logs, nunca para el cliente.
    Internal(String),
}

impl ApiError {
    /// Traduce un error de `sqlx` a `ApiError`.
    ///
    /// `mensaje_conflicto` es el mensaje que se devolverá si el error es una
    /// violación de unicidad (`23505`), por ejemplo un SKU repetido.
    pub fn desde_sqlx(err: sqlx::Error, mensaje_conflicto: &str) -> Self {
        // `as_database_error` devuelve la base concreta de PostgreSQL cuando el
        // error viene del servidor; ahí podemos inspeccionar el código SQLSTATE.
        if let Some(db) = err.as_database_error() {
            if db.is_unique_violation() {
                return ApiError::Conflict(mensaje_conflicto.to_string());
            }
            if db.is_foreign_key_violation() {
                return ApiError::BadRequest(
                    "La operación hace referencia a un registro que no existe".to_string(),
                );
            }
            if db.is_check_violation() {
                return ApiError::Validation {
                    campo: "base_datos",
                    mensaje: "Los datos no cumplen una restricción de la base de datos".to_string(),
                };
            }
        }
        // Cualquier otro error de BD es interno y se registra en los logs.
        ApiError::Internal(format!("Error de PostgreSQL: {err}"))
    }

    /// Traduce un error de SeaORM a `ApiError`.
    ///
    /// SeaORM envuelve los errores de sqlx en `DbErr::Exec` o `DbErr::Query`
    /// con `RuntimeErr::SqlxError`. Hacemos pattern matching para detectar
    /// duplicados (unique violation) y devolver 409 en lugar de 500.
    pub fn desde_sea_orm(err: sea_orm::DbErr, mensaje_conflicto: &str) -> Self {
        use sea_orm::{DbErr, RuntimeErr};

        match &err {
            DbErr::Exec(RuntimeErr::SqlxError(sqlx::Error::Database(db)))
            | DbErr::Query(RuntimeErr::SqlxError(sqlx::Error::Database(db))) => {
                if db.is_unique_violation() {
                    return ApiError::Conflict(mensaje_conflicto.to_string());
                }
                if db.is_check_violation() {
                    return ApiError::Validation {
                        campo: "base_datos",
                        mensaje: "Los datos no cumplen una restricción de la base de datos"
                            .to_string(),
                    };
                }
            }
            _ => {}
        }

        ApiError::Internal(format!("Error de SeaORM: {err}"))
    }
}

/// Conversión automática para consultas que no pueden violar restricciones
/// (SELECT, DELETE por id...). Cualquier error se trata como interno.
impl From<sqlx::Error> for ApiError {
    fn from(err: sqlx::Error) -> Self {
        ApiError::Internal(format!("Error de PostgreSQL: {err}"))
    }
}

/// Igual que arriba, para operaciones de SeaORM sin conflicto esperado.
impl From<sea_orm::DbErr> for ApiError {
    fn from(err: sea_orm::DbErr) -> Self {
        ApiError::Internal(format!("Error de SeaORM: {err}"))
    }
}

/// Implementación del trait `IntoResponse`: enseña a axum cómo se escribe
/// nuestro `ApiError` en la respuesta HTTP.
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        // `reintentar_en` se rellena solo en el caso 429 para añadir la cabecera
        // HTTP `Retry-After`.
        let mut reintentar_en: Option<u64> = None;

        let (status, codigo, mensaje, campo) = match self {
            ApiError::BadRequest(mensaje) => {
                (StatusCode::BAD_REQUEST, "PETICION_INVALIDA", mensaje, None)
            }
            ApiError::Validation { campo, mensaje } => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "VALIDACION",
                mensaje,
                Some(campo),
            ),
            ApiError::Unauthorized(mensaje) => {
                (StatusCode::UNAUTHORIZED, "NO_AUTORIZADO", mensaje, None)
            }
            ApiError::CsrfInvalido(mensaje) => {
                (StatusCode::FORBIDDEN, "CSRF_INVALIDO", mensaje, None)
            }
            ApiError::NotFound(mensaje) => (StatusCode::NOT_FOUND, "NO_ENCONTRADO", mensaje, None),
            ApiError::Conflict(mensaje) => (StatusCode::CONFLICT, "CONFLICTO", mensaje, None),
            ApiError::PayloadTooLarge(mensaje) => (
                StatusCode::PAYLOAD_TOO_LARGE,
                "CUERPO_DEMASIADO_GRANDE",
                mensaje,
                None,
            ),
            ApiError::UnsupportedMediaType(mensaje) => (
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "TIPO_NO_SOPORTADO",
                mensaje,
                None,
            ),
            ApiError::MethodNotAllowed(mensaje) => (
                StatusCode::METHOD_NOT_ALLOWED,
                "METODO_NO_PERMITIDO",
                mensaje,
                None,
            ),
            ApiError::TooManyRequests(segundos) => {
                reintentar_en = Some(segundos);
                (
                    StatusCode::TOO_MANY_REQUESTS,
                    "DEMASIADAS_PETICIONES",
                    format!("Demasiadas peticiones. Reintenta en {segundos} segundos."),
                    None,
                )
            }
            ApiError::Internal(detalle) => {
                // El detalle técnico solo va al log del servidor.
                tracing::error!(error = %detalle, "Error interno no controlado");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ERROR_INTERNO",
                    "Error interno del servidor".to_string(),
                    None,
                )
            }
        };

        let cuerpo = ErrorResponse {
            codigo,
            mensaje,
            campo,
        };
        let mut respuesta = (status, Json(cuerpo)).into_response();

        // `let` encadenado (disponible desde Rust 1.88 / edición 2024):
        // solo añade la cabecera si hay 429 y el número es convertible.
        if let Some(segundos) = reintentar_en
            && let Ok(valor) = HeaderValue::from_str(&segundos.to_string())
        {
            respuesta.headers_mut().insert(RETRY_AFTER, valor);
        }

        respuesta
    }
}
