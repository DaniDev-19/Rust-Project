//! # Rutas de la API
//!
//! Este archivo (`routes/mod.rs`) es el "mapa" de endpoints. Declara los
//! submódulos que están en la carpeta `routes/` y los une en un único `Router`.
//!
//! ## Diferencia entre rutas públicas y protegidas
//! - **Públicas**: `/health`, `/auth/registro`, `/auth/login`, `/auth/csrf` y
//!   `/auth/logout`. Registro y login llevan un rate limit más estricto para
//!   frenar fuerza bruta; todas las mutantes pasan por el middleware CSRF.
//! - **Protegidas**: `/notas/*`, `/productos/*` y `/auth/perfil`. Se agrupan en
//!   un router aparte y se les aplica `.route_layer(...)` con el middleware
//!   [`crate::auth::exigir_token`], que lee el JWT de la cookie HttpOnly; así
//!   ninguna ruta de ese grupo puede quedar accidentalmente sin autenticación.
//!
//! ## Conceptos de Rust
//! - **`Router<AppState>` vs `Router`**: un router con estado pendiente
//!   (`Router<AppState>`) se convierte en `Router` final al llamar a
//!   `.with_state(state)`.
//! - **`.merge(router)`**: combina dos routers con el mismo tipo de estado.
//! - **`.route_layer(layer)`**: aplica un middleware SOLO a las rutas ya
//!   registradas (no al fallback).
//! - **`.fallback(f)`: función para peticiones que no coinciden con ninguna ruta.

pub mod auth;
pub mod notas;
pub mod productos;
pub mod salud;

use axum::{
    Router, middleware,
    routing::{get, post},
};

use crate::{handlers, security, state::AppState};

/// Construye el router completo de la API.
pub fn router(state: AppState) -> Router {
    let config = state.config.clone();

    // Las rutas de registro/login tienen un límite de peticiones más bajo:
    // así un atacante no puede probar miles de contraseñas por segundo.
    let auth_publicas = security::aplicar_rate_limit(
        auth::router(),
        config.rate_limit_auth_por_segundo,
        config.rate_limit_auth_burst,
    );

    // Todo lo que se añada a este router pasa obligatoriamente por el
    // middleware que valida el JWT de la cookie antes de llegar al handler.
    let protegidas = Router::new()
        .merge(notas::router())
        .merge(productos::router())
        .route("/auth/perfil", get(handlers::auth::perfil))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            crate::auth::exigir_token,
        ));

    Router::new()
        .merge(salud::router())
        .merge(auth_publicas)
        // CSRF y logout son públicos (no exigen JWT) y tienen solo el rate
        // limit global, no el estricto de login/registro.
        .route("/auth/csrf", get(handlers::auth::csrf))
        .route("/auth/logout", post(handlers::auth::logout))
        .merge(protegidas)
        // Middleware CSRF para TODOS los métodos mutantes (incluidos login,
        // registro y logout). Las peticiones seguras GET/HEAD/OPTIONS pasan.
        .layer(middleware::from_fn_with_state(
            state.clone(),
            crate::csrf::exigir_csrf,
        ))
        .fallback(handlers::ruta_no_encontrada)
        .method_not_allowed_fallback(handlers::metodo_no_permitido)
        .with_state(state)
}
