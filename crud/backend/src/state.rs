//! # Estado compartido de la aplicación
//!
//! `AppState` es el estado que axum inyecta en cada handler mediante el
//! extractor `State<AppState>`. Se construye una sola vez en `main` y se clona
//! (es barato) en cada petición.
//!
//! ## Un único pool para sqlx y SeaORM
//! - `pool` (`sqlx::PgPool`) se usa en las consultas SQL explícitas (notas y
//!   usuarios).
//! - `db` (`sea_orm::DatabaseConnection`) se usa con el ORM (productos).
//!
//! Para no abrir dos pools de conexiones al mismo PostgreSQL, creamos el pool
//! con sqlx y se lo pasamos a SeaORM con
//! `SqlxPostgresConnector::from_sqlx_postgres_pool(pool.clone())`. SeaORM
//! reutiliza exactamente las mismas conexiones.
//!
//! ## Conceptos de Rust
//! - **`Arc<T>`** (*Atomically Reference Counted*): puntero compartido y seguro
//!   entre hilos. Lo usamos para compartir `Config` sin clonar sus `String` en
//!   cada petición.
//! - **`#[derive(Clone)]`**: axum necesita clonar el estado; `PgPool`,
//!   `DatabaseConnection` y `Arc` son "clones baratos" (comparten el recurso
//!   interno, no lo duplican).

use std::{sync::Arc, time::Duration};

use sea_orm::{DatabaseConnection, SqlxPostgresConnector};
use sqlx::{PgPool, postgres::PgPoolOptions};
use thiserror::Error;

use crate::config::Config;

/// Errores al inicializar la conexión y las migraciones.
#[derive(Debug, Error)]
pub enum StateError {
    #[error("No se pudo conectar a PostgreSQL: {0}")]
    Conexion(#[from] sqlx::Error),

    #[error("No se pudieron ejecutar las migraciones: {0}")]
    Migraciones(#[from] sqlx::migrate::MigrateError),
}

/// Estado global compartido por todos los handlers.
#[derive(Clone)]
pub struct AppState {
    /// Pool de conexiones de sqlx (consultas SQL crudas).
    pub pool: PgPool,
    /// Conexión de SeaORM que envuelve el MISMO pool anterior.
    pub db: DatabaseConnection,
    /// Configuración de la app (JWT, rate limit, etc.).
    pub config: Arc<Config>,
}

impl AppState {
    /// Abre el pool, ejecuta las migraciones y construye el estado.
    ///
    /// `#[from]` de `thiserror` genera las conversiones `From<sqlx::Error>` y
    /// `From<MigrateError>` para `StateError`, así que `?` convierte solo.
    pub async fn connect(config: Arc<Config>) -> Result<Self, StateError> {
        let pool = PgPoolOptions::new()
            // Límite de conexiones simultáneas: evita agotar PostgreSQL.
            .max_connections(10)
            // Si no hay conexión libre en 5 s, falla en vez de colgarse.
            .acquire_timeout(Duration::from_secs(5))
            // Cierra conexiones inactivas tras 10 minutos.
            .idle_timeout(Some(Duration::from_secs(600)))
            // Renueva cualquier conexión a los 30 minutos.
            .max_lifetime(Some(Duration::from_secs(1800)))
            .connect(&config.database_url)
            .await?;

        // Ejecuta los archivos de `backend/migrations/` pendientes. La ruta es
        // relativa a la raíz del crate (donde está Cargo.toml) y se resuelve
        // en tiempo de compilación mediante el macro `sqlx::migrate!`.
        sqlx::migrate!("./migrations").run(&pool).await?;

        // SeaORM reutiliza el mismo pool: no hay conexiones duplicadas.
        let db = SqlxPostgresConnector::from_sqlx_postgres_pool(pool.clone());

        Ok(Self { pool, db, config })
    }
}
