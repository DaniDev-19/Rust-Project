//! Rutas CRUD de notas (se montan dentro del router protegido por JWT).
//!
//! En axum 0.8 los parámetros de ruta se escriben entre llaves: `/notas/{id}`.
//! (En axum 0.7 era `/:id`; por eso se actualizó la dependencia.)

use axum::{Router, routing::get};

use crate::{handlers, state::AppState};

/// `GET/POST /notas` y `GET/PATCH/DELETE /notas/{id}`.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/notas",
            get(handlers::notas::listar_notas).post(handlers::notas::crear_nota),
        )
        .route(
            "/notas/{id}",
            get(handlers::notas::obtener_nota)
                .patch(handlers::notas::actualizar_nota)
                .delete(handlers::notas::eliminar_nota),
        )
}
