//! Ruta pública de salud (`GET /health`).

use axum::{Router, routing::get};

use crate::{handlers, state::AppState};

/// Devuelve el router con `/health`.
pub fn router() -> Router<AppState> {
    Router::new().route("/health", get(handlers::salud::health))
}
