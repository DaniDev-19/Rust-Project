//! # Paginación
//!
//! Los listados (`GET /notas`, `GET /productos`) aceptan los parámetros de
//! consulta `?limite=20&offset=0`. Este módulo define:
//! - [`PaginacionQuery`]: lo que llega en la URL (campos `Option<u32>`).
//! - [`Paginacion`]: los valores ya validados que usan los handlers.
//!
//! ## Conceptos de Rust
//! - **Deserialización de query strings**: el extractor `Query<T>` de axum
//!   convierte `?limite=10&offset=5` en `PaginacionQuery { limite: Some(10),
//!   offset: Some(5) }` con serde.
//! - **Conversión segura entre enteros**: `u64::from(u32)` nunca falla; para
//!   pasar a `i64` en sqlx usamos `i64::from(u64)`? No existe, pero como el
//!   límite está acotado a 100 y `offset` a 1 000 000, `try_from` es seguro.

use serde::Deserialize;

use crate::errors::ApiError;

/// Límite de elementos por página si el cliente no envía `limite`.
pub const LIMITE_POR_DEFECTO: u32 = 20;
/// Máximo de elementos que un cliente puede pedir de una vez.
pub const LIMITE_MAXIMO: u32 = 100;
/// Desplazamiento máximo permitido (evita consultas con OFFSET gigantes).
pub const OFFSET_MAXIMO: u32 = 1_000_000;

/// Parámetros de paginación tal como llegan en la query string.
#[derive(Debug, Deserialize)]
pub struct PaginacionQuery {
    pub limite: Option<u32>,
    pub offset: Option<u32>,
}

/// Parámetros de paginación ya validados y listos para usar.
#[derive(Debug, Clone, Copy)]
pub struct Paginacion {
    pub limite: u64,
    pub offset: u64,
}

impl Paginacion {
    /// Valida los parámetros y aplica los valores por defecto.
    pub fn desde_query(query: PaginacionQuery) -> Result<Self, ApiError> {
        let limite = query.limite.unwrap_or(LIMITE_POR_DEFECTO);
        if limite == 0 || limite > LIMITE_MAXIMO {
            return Err(ApiError::Validation {
                campo: "limite",
                mensaje: format!("debe estar entre 1 y {LIMITE_MAXIMO}"),
            });
        }

        let offset = query.offset.unwrap_or(0);
        if offset > OFFSET_MAXIMO {
            return Err(ApiError::Validation {
                campo: "offset",
                mensaje: format!("no puede superar {OFFSET_MAXIMO}"),
            });
        }

        Ok(Self {
            limite: u64::from(limite),
            offset: u64::from(offset),
        })
    }

    /// Convierte el límite a `i64` (para binds de sqlx). Es seguro porque el
    /// límite ya está acotado a 100.
    pub fn limite_i64(&self) -> i64 {
        i64::try_from(self.limite).unwrap_or(i64::MAX)
    }

    /// Convierte el offset a `i64` (para binds de sqlx).
    pub fn offset_i64(&self) -> i64 {
        i64::try_from(self.offset).unwrap_or(i64::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usa_valores_por_defecto() {
        let paginacion = Paginacion::desde_query(PaginacionQuery {
            limite: None,
            offset: None,
        })
        .unwrap();
        assert_eq!(paginacion.limite, u64::from(LIMITE_POR_DEFECTO));
        assert_eq!(paginacion.offset, 0);
    }

    #[test]
    fn rechaza_limites_fuera_de_rango() {
        assert!(
            Paginacion::desde_query(PaginacionQuery {
                limite: Some(0),
                offset: None,
            })
            .is_err()
        );
        assert!(
            Paginacion::desde_query(PaginacionQuery {
                limite: Some(LIMITE_MAXIMO + 1),
                offset: None,
            })
            .is_err()
        );
        assert!(
            Paginacion::desde_query(PaginacionQuery {
                limite: None,
                offset: Some(OFFSET_MAXIMO + 1),
            })
            .is_err()
        );
    }
}
