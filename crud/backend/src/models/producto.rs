//! # Entidad Producto (SeaORM)
//!
//! Este archivo combina dos cosas:
//! 1. La **entidad SeaORM** (`Model`, `Entity`, `Column`, `ActiveModel`,
//!    `Relation`) generada por `#[derive(DeriveEntityModel)]`.
//! 2. Los **DTOs** de entrada (`CrearProducto`, `ActualizarProducto`) con serde.
//!
//! ## ¿Cómo funciona `DeriveEntityModel`?
//! El macro lee los atributos `#[sea_orm(...)]` y genera:
//! - `Entity`: representa la tabla (`productos`) y tiene métodos como
//!   `Entity::find()`, `Entity::find_by_id(id)`, `Entity::delete_by_id(id)`.
//! - `Column`: un enum con cada columna (`Column::Id`, `Column::Sku`...) para
//!   filtros y ordenamientos tipados.
//! - `ActiveModel`: el "borrador" de una fila; sus campos son `ActiveValue<T>`
//!   (`Set(valor)`, `Unchanged(valor)`, `NotSet`). Se usa para `INSERT`/`UPDATE`.
//! - `Model`: la fila ya persistida, con tipos normales (`i64`, `String`...).
//!
//! ## Conceptos de Rust
//! - **Macros de derive**: `#[derive(Serialize, Deserialize)]` (serde),
//!   `#[derive(FromRow)]` (sqlx) y `#[derive(DeriveEntityModel)]` (SeaORM)
//!   generan código en tiempo de compilación.
//! - **Enums vacíos** (`enum Relation {}`): esta tabla aún no tiene relaciones
//!   con otras; el enum debe existir para que el derive compile.
//! - **`impl ActiveModelBehavior for ActiveModel {}`**: hooks opcionales de
//!   SeaORM; vacío significa comportamiento por defecto.

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/// Fila de la tabla `productos`.
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize)]
#[sea_orm(table_name = "productos")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub nombre: String,
    /// El SKU es único a nivel de base de datos (restricción UNIQUE).
    #[sea_orm(unique)]
    pub sku: String,
    /// Precio guardado en centavos para evitar errores de coma flotante.
    pub precio_centavos: i64,
    pub stock: i32,
    pub activo: bool,
    pub creado_en: DateTime<Utc>,
    pub actualizado_en: DateTime<Utc>,
}

/// Relaciones con otras tablas (vacío por ahora).
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

/// Cuerpo esperado en `POST /productos`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrearProducto {
    pub nombre: String,
    pub sku: String,
    /// Si se omite en el JSON, serde usa `0` gracias a `#[serde(default)]`.
    #[serde(default)]
    pub precio_centavos: i64,
    #[serde(default)]
    pub stock: i32,
}

/// Cuerpo esperado en `PATCH /productos/{id}`.
///
/// Todos los campos son `Option<T>`: solo se actualizan los que llegan.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActualizarProducto {
    pub nombre: Option<String>,
    pub sku: Option<String>,
    pub precio_centavos: Option<i64>,
    pub stock: Option<i32>,
    pub activo: Option<bool>,
}
