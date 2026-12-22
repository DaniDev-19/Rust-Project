//! Rutas públicas de autenticación (con rate limit estricto en `routes/mod.rs`).
//!
//! `/auth/perfil` NO está aquí: requiere JWT, así que vive en el router
//! protegido de `routes/mod.rs`.

use axum::{Router, routing::post};

use crate::{handlers, state::AppState};

/// `POST /auth/registro` y `POST /auth/login`.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/auth/registro", post(handlers::auth::registro))
        .route("/auth/login", post(handlers::auth::login))
}
