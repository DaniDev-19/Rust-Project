//! # Validación de entradas
//!
//! Funciones pequeñas y explícitas para validar los datos que llegan del
//! cliente. Se hace a mano (sin librería de validación) para que se vea
//! claramente la regla y el mensaje de error en español.
//!
//! ## Ideas importantes
//! - **Nunca confiar en el cliente**: aunque el frontend valide, la API debe
//!   validar de nuevo.
//! - Las funciones devuelven el valor **normalizado** (por ejemplo, `trim()` o
//!   email en minúsculas) o un `ApiError::Validation` (HTTP 422).
//! - Se usa `.chars().count()` en vez de `.len()` porque `String::len()` cuenta
//!   bytes UTF-8 y queremos contar caracteres reales (los límites de
//!   `VARCHAR(n)` en PostgreSQL también son caracteres).
//! - `?` propaga el primer error: si un campo falla, se responde de inmediato.

use crate::errors::ApiError;

/// Límites alineados con las columnas `VARCHAR(n)` de las migraciones.
pub const MAX_TITULO: usize = 160;
pub const MAX_CONTENIDO: usize = 10_000;
pub const MAX_NOMBRE_PRODUCTO: usize = 160;
pub const MAX_SKU: usize = 64;
pub const MAX_NOMBRE_USUARIO: usize = 120;
pub const MAX_EMAIL: usize = 254;
pub const MIN_PASSWORD: usize = 8;
pub const MAX_PASSWORD: usize = 128;
/// Tope razonable para precios: 999 999 999 999 centavos.
pub const MAX_PRECIO_CENTAVOS: i64 = 999_999_999_999;
/// Tope razonable para existencias.
pub const MAX_STOCK: i32 = 10_000_000;

/// Atajo para construir un error de validación de un campo.
fn error_campo(campo: &'static str, mensaje: impl Into<String>) -> ApiError {
    ApiError::Validation {
        campo,
        mensaje: mensaje.into(),
    }
}

/// Valida un texto obligatorio: recorta espacios, rechaza vacío, caracteres de
/// control y textos más largos que `max`.
pub fn texto_requerido(valor: &str, campo: &'static str, max: usize) -> Result<String, ApiError> {
    let limpio = valor.trim();

    if limpio.is_empty() {
        return Err(error_campo(campo, "no puede estar vacío"));
    }
    if limpio.chars().count() > max {
        return Err(error_campo(
            campo,
            format!("no puede superar {max} caracteres"),
        ));
    }
    // `char::is_control` incluye saltos de línea, tabuladores, etc. En títulos,
    // nombres y SKUs no tienen sentido y podrían usarse para inyección en logs.
    if limpio.chars().any(char::is_control) {
        return Err(error_campo(
            campo,
            "contiene caracteres de control no permitidos",
        ));
    }

    Ok(limpio.to_string())
}

/// Valida un texto libre (como el contenido de una nota): recorta espacios y
/// limita la longitud, pero permite saltos de línea y tabuladores.
pub fn texto_libre(valor: &str, campo: &'static str, max: usize) -> Result<String, ApiError> {
    let limpio = valor.trim();

    if limpio.chars().count() > max {
        return Err(error_campo(
            campo,
            format!("no puede superar {max} caracteres"),
        ));
    }

    Ok(limpio.to_string())
}

/// Valida y normaliza un SKU: recorta, pasa a mayúsculas y permite solo
/// letras ASCII, números, `-` y `_`.
///
/// Normalizar a mayúsculas evita que `abc-1` y `ABC-1` se consideren SKUs
/// distintos en la base de datos.
pub fn sku(valor: &str) -> Result<String, ApiError> {
    let limpio = texto_requerido(valor, "sku", MAX_SKU)?;
    let normalizado = limpio.to_ascii_uppercase();

    if !normalizado
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(error_campo(
            "sku",
            "solo permite letras, números, guiones (-) y guiones bajos (_)",
        ));
    }

    Ok(normalizado)
}

/// Valida y normaliza un email: recorta, pasa a minúsculas y comprueba un
/// formato básico (una sola `@`, dominio con punto, sin espacios).
///
/// No pretende ser la RFC completa; es suficiente para un CRUD y evita basura
/// evidente. La unicidad se comprueba en PostgreSQL.
pub fn email(valor: &str) -> Result<String, ApiError> {
    let limpio = texto_requerido(valor, "email", MAX_EMAIL)?.to_lowercase();

    let mut partes = limpio.split('@');
    let local = partes.next().unwrap_or_default();
    let dominio = partes.next().unwrap_or_default();

    let valido = !local.is_empty()
        && !dominio.is_empty()
        && partes.next().is_none()
        && dominio.contains('.')
        && !dominio.starts_with('.')
        && !dominio.ends_with('.')
        && !limpio.chars().any(char::is_whitespace)
        && !limpio.contains("..");

    if !valido {
        return Err(error_campo("email", "no tiene un formato válido"));
    }

    Ok(limpio)
}

/// Valida una contraseña. No se recorta: los espacios forman parte de ella.
pub fn password(valor: &str) -> Result<String, ApiError> {
    let cantidad = valor.chars().count();

    if !(MIN_PASSWORD..=MAX_PASSWORD).contains(&cantidad) {
        return Err(error_campo(
            "password",
            format!("debe tener entre {MIN_PASSWORD} y {MAX_PASSWORD} caracteres"),
        ));
    }

    Ok(valor.to_string())
}

/// Valida que un entero de 64 bits esté dentro de `[min, max]`.
pub fn entero_i64(valor: i64, campo: &'static str, min: i64, max: i64) -> Result<i64, ApiError> {
    if valor < min || valor > max {
        return Err(error_campo(
            campo,
            format!("debe estar entre {min} y {max}"),
        ));
    }
    Ok(valor)
}

/// Valida que un entero de 32 bits esté dentro de `[min, max]`.
pub fn entero_i32(valor: i32, campo: &'static str, min: i32, max: i32) -> Result<i32, ApiError> {
    if valor < min || valor > max {
        return Err(error_campo(
            campo,
            format!("debe estar entre {min} y {max}"),
        ));
    }
    Ok(valor)
}

/// Precio en centavos: entero no negativo y con un máximo razonable.
pub fn precio_centavos(valor: i64) -> Result<i64, ApiError> {
    entero_i64(valor, "precio_centavos", 0, MAX_PRECIO_CENTAVOS)
}

/// Stock: entero no negativo y con un máximo razonable.
pub fn stock(valor: i32) -> Result<i32, ApiError> {
    entero_i32(valor, "stock", 0, MAX_STOCK)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titulo_vacio_o_con_controles_es_rechazado() {
        assert!(matches!(
            texto_requerido("   ", "titulo", MAX_TITULO),
            Err(ApiError::Validation {
                campo: "titulo",
                ..
            })
        ));
        assert!(texto_requerido("hola\nmundo", "titulo", MAX_TITULO).is_err());
    }

    #[test]
    fn titulo_respeta_el_maximo() {
        let largo = "a".repeat(MAX_TITULO + 1);
        assert!(texto_requerido(&largo, "titulo", MAX_TITULO).is_err());
        let justo = "a".repeat(MAX_TITULO);
        assert!(texto_requerido(&justo, "titulo", MAX_TITULO).is_ok());
    }

    #[test]
    fn sku_se_normaliza_a_mayusculas_y_valida_caracteres() {
        assert_eq!(sku("  abc-123 ").unwrap(), "ABC-123");
        assert!(sku("sku con espacios").is_err());
        assert!(sku("").is_err());
        assert!(sku("ñandú").is_err());
    }

    #[test]
    fn email_se_normaliza_y_valida() {
        assert_eq!(
            email("  Usuario@Ejemplo.COM ").unwrap(),
            "usuario@ejemplo.com"
        );
        assert!(email("sin-arroba.com").is_err());
        assert!(email("a@b").is_err());
        assert!(email("a@@b.com").is_err());
        assert!(email("a b@c.com").is_err());
    }

    #[test]
    fn password_respeta_longitud() {
        assert!(password("1234567").is_err());
        assert!(password("12345678").is_ok());
        assert!(password(&"x".repeat(MAX_PASSWORD + 1)).is_err());
    }

    #[test]
    fn precio_y_stock_rechazan_negativos() {
        assert!(matches!(
            precio_centavos(-1),
            Err(ApiError::Validation {
                campo: "precio_centavos",
                ..
            })
        ));
        assert!(precio_centavos(0).is_ok());
        assert!(stock(-5).is_err());
        assert!(stock(0).is_ok());
    }
}
