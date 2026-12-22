//! # Handlers de productos (SeaORM)
//!
//! Mismo CRUD que las notas, pero usando el ORM SeaORM para comparar ambos
//! enfoques:
//! - `Producto::find()` construye un `SELECT` tipado.
//! - `.filter(producto::Column::Sku.eq(...))` añade `WHERE`.
//! - `ActiveModel` se usa para `INSERT` y `UPDATE`.
//!
//! ## Patrones de Rust
//! - **`ActiveValue::Set(valor)`**: marca un campo del `ActiveModel` como
//!   modificado. `..Default::default()` deja el resto en `NotSet` (la BD
//!   decidirá, por ejemplo, el `id` con `BIGSERIAL`).
//! - **`Into` / `.into()`**: convierte `Model` en `ActiveModel` para editarlo.
//! - **Mapeo de errores**: `ApiError::desde_sea_orm(e, "...")` traduce una
//!   violación de unicidad del SKU (restricción UNIQUE) en un 409 en vez de 500.
//!   Al no hacer un `SELECT` previo evitamos la condición de carrera entre dos
//!   peticiones que crean el mismo SKU a la vez.

use axum::{Json, extract::State, http::StatusCode};
use chrono::Utc;
use sea_orm::{ActiveModelTrait, ActiveValue::Set, EntityTrait, QueryOrder, QuerySelect};

use crate::{
    errors::ApiError,
    extractors::{ApiJson, ApiPath, ApiQuery},
    models::{
        paginacion::{Paginacion, PaginacionQuery},
        producto::{self, ActualizarProducto, CrearProducto, Entity as Producto, Model},
    },
    state::AppState,
    validation,
};

/// `GET /productos?limite=&offset=` — lista productos del más reciente al más antiguo.
pub async fn listar_productos(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<PaginacionQuery>,
) -> Result<Json<Vec<Model>>, ApiError> {
    let paginacion = Paginacion::desde_query(query)?;

    let items = Producto::find()
        .order_by_desc(producto::Column::Id)
        .limit(paginacion.limite)
        .offset(paginacion.offset)
        .all(&state.db)
        .await
        .map_err(ApiError::from)?;

    Ok(Json(items))
}

/// `GET /productos/{id}` — devuelve un producto o 404.
pub async fn obtener_producto(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<i64>,
) -> Result<Json<Model>, ApiError> {
    let item = Producto::find_by_id(id)
        .one(&state.db)
        .await
        .map_err(ApiError::from)?
        .ok_or_else(|| ApiError::NotFound("Producto no encontrado".to_string()))?;

    Ok(Json(item))
}

/// `POST /productos` — crea un producto y responde 201.
pub async fn crear_producto(
    State(state): State<AppState>,
    ApiJson(payload): ApiJson<CrearProducto>,
) -> Result<(StatusCode, Json<Model>), ApiError> {
    let nombre =
        validation::texto_requerido(&payload.nombre, "nombre", validation::MAX_NOMBRE_PRODUCTO)?;
    let sku = validation::sku(&payload.sku)?;
    let precio_centavos = validation::precio_centavos(payload.precio_centavos)?;
    let stock = validation::stock(payload.stock)?;

    // Ambos timestamps se generan en Rust para que el INSERT no dependa de
    // funciones de la BD. (En notas usamos NOW() de PostgreSQL.)
    let ahora = Utc::now();

    let nuevo = producto::ActiveModel {
        nombre: Set(nombre),
        sku: Set(sku),
        precio_centavos: Set(precio_centavos),
        stock: Set(stock),
        activo: Set(true),
        creado_en: Set(ahora),
        actualizado_en: Set(ahora),
        // El resto de campos (`id`) queda en `NotSet` y lo genera Postgres.
        ..Default::default()
    };

    let creado = nuevo
        .insert(&state.db)
        .await
        // Si el SKU ya existe, PostgreSQL devuelve unique violation (23505) y
        // este helper lo convierte en 409 Conflict.
        .map_err(|error| ApiError::desde_sea_orm(error, "Ya existe un producto con ese SKU"))?;

    Ok((StatusCode::CREATED, Json(creado)))
}

/// `PATCH /productos/{id}` — actualización parcial.
pub async fn actualizar_producto(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<i64>,
    ApiJson(payload): ApiJson<ActualizarProducto>,
) -> Result<Json<Model>, ApiError> {
    let modelo = Producto::find_by_id(id)
        .one(&state.db)
        .await
        .map_err(ApiError::from)?
        .ok_or_else(|| ApiError::NotFound("Producto no encontrado".to_string()))?;

    // Convertimos la fila (`Model`) en un borrador editable (`ActiveModel`).
    let mut activo: producto::ActiveModel = modelo.into();

    if let Some(nombre) = payload.nombre {
        let nombre =
            validation::texto_requerido(&nombre, "nombre", validation::MAX_NOMBRE_PRODUCTO)?;
        activo.nombre = Set(nombre);
    }

    if let Some(sku) = payload.sku {
        activo.sku = Set(validation::sku(&sku)?);
    }

    if let Some(precio) = payload.precio_centavos {
        activo.precio_centavos = Set(validation::precio_centavos(precio)?);
    }

    if let Some(stock) = payload.stock {
        activo.stock = Set(validation::stock(stock)?);
    }

    if let Some(estado_activo) = payload.activo {
        activo.activo = Set(estado_activo);
    }

    activo.actualizado_en = Set(Utc::now());

    let actualizado = activo
        .update(&state.db)
        .await
        // Un SKU repetido en el PATCH también se traduce a 409.
        .map_err(|error| ApiError::desde_sea_orm(error, "Ya existe otro producto con ese SKU"))?;

    Ok(Json(actualizado))
}

/// `DELETE /productos/{id}` — borra un producto y responde 204.
pub async fn eliminar_producto(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<i64>,
) -> Result<StatusCode, ApiError> {
    let resultado = Producto::delete_by_id(id)
        .exec(&state.db)
        .await
        .map_err(ApiError::from)?;

    if resultado.rows_affected == 0 {
        return Err(ApiError::NotFound("Producto no encontrado".to_string()));
    }

    Ok(StatusCode::NO_CONTENT)
}
