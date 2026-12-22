//! # Handler de salud
//!
//! `GET /health` es público y sirve para que un monitor o balanceador sepa que
//! el servidor está vivo y que la base de datos responde. Ejecuta un
//! `SELECT 1` barato contra el pool.

use axum::{Json, extract::State};
use serde::Serialize;

use crate::{errors::ApiError, state::AppState};

/// Respuesta JSON de `/health`.
#[derive(Debug, Serialize)]
pub struct EstadoSalud {
    pub estado: &'static str,
    pub base_datos: &'static str,
}

/// Comprueba la conexión con PostgreSQL y devuelve el estado.
///
/// Si la consulta falla, `ApiError::from` convierte el error de sqlx en un 500
/// JSON (el detalle solo se registra en logs).
pub async fn health(State(state): State<AppState>) -> Result<Json<EstadoSalud>, ApiError> {
    sqlx::query("SELECT 1")
        .execute(&state.pool)
        .await
        .map_err(ApiError::from)?;

    Ok(Json(EstadoSalud {
        estado: "ok",
        base_datos: "ok",
    }))
}
