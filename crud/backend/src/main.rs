//! # Punto de entrada del backend
//!
//! Este archivo solo hace el "bootstrap" de la aplicación:
//! 1. Carga el `.env` y configura los logs (`tracing`).
//! 2. Lee y valida la configuración.
//! 3. Conecta a PostgreSQL, ejecuta migraciones y crea el estado compartido.
//! 4. Construye el router y le aplica las capas de seguridad.
//! 5. Levanta el servidor con apagado ordenado (*graceful shutdown*).
//!
//! ## Sistema de módulos
//! Cada `mod xxx;` hace que el compilador busque `src/xxx.rs` o
//! `src/xxx/mod.rs`. En este proyecto las carpetas usan `mod.rs`: por ejemplo
//! `mod routes;` carga `src/routes/mod.rs`, y ese archivo declara
//! `pub mod notas;` que carga `src/routes/notas.rs`. Así cada carpeta contiene
//! todos sus archivos y no queda un `routes.rs` suelto junto a `routes/`.
//!
//! ## `#[tokio::main]`
//! Es un macro que envuelve nuestra función `async fn main` en un runtime de
//! tokio y la ejecuta. Sin él, no podríamos usar `.await` en `main`.

mod auth;
mod config;
mod cookies;
mod csrf;
mod errors;
mod extractors;
mod handlers;
mod models;
mod routes;
mod security;
mod state;
mod validation;

use std::net::SocketAddr;
use std::sync::Arc;

use tokio::net::TcpListener;
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

use crate::{config::Config, state::AppState};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // `dotenvy::dotenv()` carga las variables del archivo `.env` al entorno.
    // En producción normalmente no hay `.env` y se usan variables reales; por
    // eso ignoramos el error con `.ok()`.
    dotenvy::dotenv().ok();

    inicializar_tracing();

    // `Arc<Config>` permite compartir la configuración entre todas las
    // peticiones sin clonarla en cada una.
    let config = Arc::new(Config::from_env()?);

    // Conecta el pool, ejecuta `migrations/` y crea la conexión SeaORM.
    let state = AppState::connect(config.clone()).await?;

    // Router con todas las rutas...
    let app = routes::router(state);
    // ...y capas de seguridad/observabilidad (timeout, rate limit, headers, CORS...).
    let app = security::aplicar_capas(app, &config);

    let listener = TcpListener::bind(&config.server_addr)
        .await
        .map_err(|error| format!("No se pudo enlazar {}: {error}", config.server_addr))?;
    let direccion = listener.local_addr()?;

    tracing::info!(%direccion, "API lista");

    // `into_make_service_with_connect_info::<SocketAddr>()` adjunta la IP del
    // cliente a cada petición: tower-governor la usa como clave del rate limit.
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;

    Ok(())
}

/// Configura `tracing` para imprimir logs con filtro desde `RUST_LOG`.
fn inicializar_tracing() {
    // `EnvFilter` lee `RUST_LOG` (por ejemplo "info,backend=debug"). Si no está
    // definido, usamos un valor por defecto razonable.
    let filtro = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "info,backend=debug".to_string().into());

    // `.init()` se llama una sola vez al arrancar; combina el filtro con una
    // capa que imprime en consola.
    tracing_subscriber::registry()
        .with(filtro)
        .with(tracing_subscriber::fmt::layer())
        .init();
}

/// Espera a `Ctrl+C` (SIGINT) o `SIGTERM` para apagar el servidor de forma
/// ordenada, dejando terminar las peticiones en curso.
///
/// `tokio::select!` ejecuta varias `Future` a la vez y continúa con la primera
/// que termine. En Linux/macOS escuchamos también `SIGTERM` (el que envían
/// Docker, systemd o Kubernetes); en otros sistemas solo queda `Ctrl+C`.
async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("No se pudo instalar el manejador de Ctrl+C");
    };

    #[cfg(unix)]
    let sigterm = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("No se pudo instalar el manejador de SIGTERM")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let sigterm = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => tracing::info!("SIGINT recibido; apagando el servidor..."),
        _ = sigterm => tracing::info!("SIGTERM recibido; apagando el servidor..."),
    }
}
