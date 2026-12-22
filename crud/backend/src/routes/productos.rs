//! Rutas CRUD de productos (se montan dentro del router protegido por JWT).

use axum::{Router, routing::get};

use crate::{handlers, state::AppState};

/// `GET/POST /productos` y `GET/PATCH/DELETE /productos/{id}`.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/productos",
            get(handlers::productos::listar_productos).post(handlers::productos::crear_producto),
        )
        .route(
            "/productos/{id}",
            get(handlers::productos::obtener_producto)
                .patch(handlers::productos::actualizar_producto)
                .delete(handlers::productos::eliminar_producto),
        )
}
