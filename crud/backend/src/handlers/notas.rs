//! # Handlers de notas (sqlx / SQL explícito)
//!
//! CRUD completo de notas usando consultas SQL parametrizadas. Cada `$1`, `$2`
//! es un parámetro que se envía con `.bind(...)`: PostgreSQL los trata como
//! datos, NUNCA como SQL, así que esta forma ya es inmune a inyección SQL.
//!
//! ## Patrones de Rust que aparecen
//! - `sqlx::query_as::<_, Nota>(...)`: el tipo `Nota` implementa `FromRow`.
//! - `.fetch_all` / `.fetch_optional` / `.fetch_one`: variantes según cuántas
//!   filas esperamos.
//! - `.map_err(...)`: transforma un error en otro (`?` no convierte solo salvo
//!   que exista `From`).
//! - `.ok_or_else(|| ...)`: convierte `Option::None` en `Err(...)` de forma
//!   perezosa (la closure solo se ejecuta si es `None`).
//! - `Option::map` / `match`: para actualizaciones parciales.

use axum::{Json, extract::State, http::StatusCode};

use crate::{
    errors::ApiError,
    extractors::{ApiJson, ApiPath, ApiQuery},
    models::{
        nota::{ActualizarNota, CrearNota, Nota},
        paginacion::{Paginacion, PaginacionQuery},
    },
    state::AppState,
    validation,
};

/// `GET /notas?limite=&offset=` — lista notas de la más reciente a la más antigua.
pub async fn listar_notas(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<PaginacionQuery>,
) -> Result<Json<Vec<Nota>>, ApiError> {
    let paginacion = Paginacion::desde_query(query)?;

    let notas = sqlx::query_as::<_, Nota>(
        "SELECT id, titulo, contenido, archivada, creado_en, actualizado_en
         FROM notas
         ORDER BY id DESC
         LIMIT $1 OFFSET $2",
    )
    .bind(paginacion.limite_i64())
    .bind(paginacion.offset_i64())
    .fetch_all(&state.pool)
    .await
    .map_err(ApiError::from)?;

    Ok(Json(notas))
}

/// `GET /notas/{id}` — devuelve una nota o 404.
pub async fn obtener_nota(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<i64>,
) -> Result<Json<Nota>, ApiError> {
    let nota = sqlx::query_as::<_, Nota>(
        "SELECT id, titulo, contenido, archivada, creado_en, actualizado_en
         FROM notas
         WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await
    .map_err(ApiError::from)?
    .ok_or_else(|| ApiError::NotFound("Nota no encontrada".to_string()))?;

    Ok(Json(nota))
}

/// `POST /notas` — crea una nota y responde 201 con la nota creada.
pub async fn crear_nota(
    State(state): State<AppState>,
    ApiJson(payload): ApiJson<CrearNota>,
) -> Result<(StatusCode, Json<Nota>), ApiError> {
    let titulo = validation::texto_requerido(&payload.titulo, "titulo", validation::MAX_TITULO)?;
    let contenido =
        validation::texto_libre(&payload.contenido, "contenido", validation::MAX_CONTENIDO)?;

    // `RETURNING` devuelve la fila recién insertada con los valores generados
    // por PostgreSQL (id, archivada, creado_en, actualizado_en).
    let nota = sqlx::query_as::<_, Nota>(
        "INSERT INTO notas (titulo, contenido)
         VALUES ($1, $2)
         RETURNING id, titulo, contenido, archivada, creado_en, actualizado_en",
    )
    .bind(titulo)
    .bind(contenido)
    .fetch_one(&state.pool)
    .await
    .map_err(ApiError::from)?;

    Ok((StatusCode::CREATED, Json(nota)))
}

/// `PATCH /notas/{id}` — actualización parcial.
///
/// Solo se modifican los campos presentes (`Some(...)`). En SQL usamos
/// `COALESCE($n, columna)`: si el parámetro es `NULL`, conserva el valor actual.
pub async fn actualizar_nota(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<i64>,
    ApiJson(payload): ApiJson<ActualizarNota>,
) -> Result<Json<Nota>, ApiError> {
    // Se valida cada campo que el cliente quiera cambiar. Si manda `titulo: ""`
    // ahora recibe un 422 en vez de ignorarse en silencio.
    let titulo = match payload.titulo {
        Some(titulo) => Some(validation::texto_requerido(
            &titulo,
            "titulo",
            validation::MAX_TITULO,
        )?),
        None => None,
    };

    let contenido = match payload.contenido {
        Some(contenido) => Some(validation::texto_libre(
            &contenido,
            "contenido",
            validation::MAX_CONTENIDO,
        )?),
        None => None,
    };

    let nota = sqlx::query_as::<_, Nota>(
        "UPDATE notas
         SET titulo = COALESCE($2, titulo),
             contenido = COALESCE($3, contenido),
             archivada = COALESCE($4, archivada),
             actualizado_en = NOW()
         WHERE id = $1
         RETURNING id, titulo, contenido, archivada, creado_en, actualizado_en",
    )
    .bind(id)
    .bind(titulo)
    .bind(contenido)
    .bind(payload.archivada)
    .fetch_optional(&state.pool)
    .await
    .map_err(ApiError::from)?
    .ok_or_else(|| ApiError::NotFound("Nota no encontrada".to_string()))?;

    Ok(Json(nota))
}

/// `DELETE /notas/{id}` — borra una nota y responde 204 sin cuerpo.
pub async fn eliminar_nota(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<i64>,
) -> Result<StatusCode, ApiError> {
    let resultado = sqlx::query("DELETE FROM notas WHERE id = $1")
        .bind(id)
        .execute(&state.pool)
        .await
        .map_err(ApiError::from)?;

    // `rows_affected` es cuántas filas tocó el DELETE; 0 significa que no existía.
    if resultado.rows_affected() == 0 {
        return Err(ApiError::NotFound("Nota no encontrada".to_string()));
    }

    Ok(StatusCode::NO_CONTENT)
}
