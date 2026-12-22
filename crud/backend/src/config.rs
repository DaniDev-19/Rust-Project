//! # Configuración de la aplicación
//!
//! Este módulo lee las variables de entorno (cargadas antes por `dotenvy`) y las
//! convierte en una estructura `Config` tipada y ya validada.
//!
//! ## Conceptos de Rust que se practican aquí
//! - **Structs y campos públicos**: `Config` agrupa valores relacionados.
//! - **`Result<T, E>` y el operador `?`**: cada lectura puede fallar; `?` devuelve
//!   el error temprano al llamador sin escribir `match` en cada línea.
//! - **`thiserror::Error`**: genera automáticamente `Display` y `std::error::Error`
//!   para nuestro enum `ConfigError` a partir de los atributos `#[error("...")]`.
//! - **`Option<T>`**: para variables opcionales usamos `.unwrap_or_else(...)`.
//! - **`&'static str`**: textos fijos que viven durante todo el programa.

use std::env;

use thiserror::Error;

/// Errores posibles al construir la configuración.
///
/// `#[derive(Debug, Error)]` es un derive de la librería `thiserror`. El
/// `#[error("...")]` define el mensaje que se muestra con `Display`/`{}`.
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Falta la variable de entorno obligatoria `{0}`")]
    FaltaVariable(&'static str),

    #[error("La variable `{variable}` tiene un valor inválido: {motivo}")]
    ValorInvalido {
        variable: &'static str,
        motivo: String,
    },
}

/// Parámetros del token JWT (JSON Web Token).
#[derive(Debug, Clone)]
pub struct JwtConfig {
    /// Clave secreta HMAC-SHA256. Debe tener al menos 32 caracteres.
    pub secreto: String,
    /// Minutos que el token permanece válido desde su emisión.
    pub expiracion_minutos: i64,
}

/// Política `SameSite` de las cookies de sesión y CSRF.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SameSiteCookie {
    Lax,
    Strict,
    None,
}

impl SameSiteCookie {
    /// Acepta `lax`, `strict` o `none` (sin distinguir mayúsculas).
    pub fn parsear(valor: &str) -> Option<Self> {
        match valor.trim().to_ascii_lowercase().as_str() {
            "lax" => Some(Self::Lax),
            "strict" => Some(Self::Strict),
            "none" => Some(Self::None),
            _ => None,
        }
    }
}

/// Configuración de las cookies de sesión y CSRF.
#[derive(Debug, Clone)]
pub struct CookieConfig {
    /// Nombre de la cookie HttpOnly que lleva el JWT.
    pub sesion_nombre: String,
    /// Nombre de la cookie HttpOnly que lleva el token CSRF.
    pub csrf_nombre: String,
    /// Atributo `Secure`: obligatorio en producción con HTTPS.
    pub secure: bool,
    /// Atributo `SameSite`.
    pub samesite: SameSiteCookie,
}

/// Configuración completa del servidor.
///
/// `#[derive(Clone)]` permite clonar la configuración cómodamente (por ejemplo,
/// para envolverla en `Arc<Config>` y compartirla entre tareas sin copiar los
/// `String` en cada petición).
#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub server_addr: String,
    /// Lista de orígenes permitidos por CORS (nunca `*`).
    pub allowed_origins: Vec<String>,
    pub cookies: CookieConfig,
    pub jwt: JwtConfig,
    /// Rate limiting global por IP: tokens recargados por segundo.
    pub rate_limit_global_por_segundo: u64,
    /// Rate limiting global por IP: ráfaga máxima permitida.
    pub rate_limit_global_burst: u32,
    /// Rate limiting específico para `/auth/*` (más estricto contra fuerza bruta).
    pub rate_limit_auth_por_segundo: u64,
    pub rate_limit_auth_burst: u32,
}

impl Config {
    /// Lee y valida todas las variables de entorno.
    ///
    /// Devuelve `Result<Config, ConfigError>`: la app no arranca si falta algo
    /// crítico (`DATABASE_URL`, `JWT_SECRET`) o si un valor no tiene sentido.
    pub fn from_env() -> Result<Self, ConfigError> {
        let database_url = requerida("DATABASE_URL")?;

        let server_addr = opcional("SERVER_ADDR").unwrap_or_else(|| "127.0.0.1:3001".to_string());

        let texto_origenes =
            opcional("ALLOWED_ORIGIN").unwrap_or_else(|| "http://localhost:5173".to_string());
        let allowed_origins = parsear_origenes(&texto_origenes)?;

        let secreto = requerida("JWT_SECRET")?;
        // 32 bytes es el tamaño mínimo razonable para una clave HMAC-SHA256
        // (256 bits). Un secreto corto sería vulnerable a fuerza bruta.
        if secreto.len() < 32 {
            return Err(ConfigError::ValorInvalido {
                variable: "JWT_SECRET",
                motivo: "debe tener al menos 32 caracteres".to_string(),
            });
        }

        let expiracion_minutos = parsear_i64("JWT_EXPIRACION_MINUTOS", 60, 1, 60 * 24 * 30)?;

        let cookies = parsear_cookies()?;

        Ok(Self {
            database_url,
            server_addr,
            allowed_origins,
            cookies,
            jwt: JwtConfig {
                secreto,
                expiracion_minutos,
            },
            rate_limit_global_por_segundo: parsear_u64(
                "RATE_LIMIT_GLOBAL_POR_SEGUNDO",
                5,
                1,
                1000,
            )?,
            rate_limit_global_burst: parsear_u32("RATE_LIMIT_GLOBAL_BURST", 30, 1, 1000)?,
            rate_limit_auth_por_segundo: parsear_u64("RATE_LIMIT_AUTH_POR_SEGUNDO", 1, 1, 1000)?,
            rate_limit_auth_burst: parsear_u32("RATE_LIMIT_AUTH_BURST", 5, 1, 1000)?,
        })
    }
}

/// Lee la configuración de cookies y valida combinaciones inseguras.
fn parsear_cookies() -> Result<CookieConfig, ConfigError> {
    let sesion_nombre = opcional("COOKIE_SESION_NOMBRE").unwrap_or_else(|| "sesion".to_string());
    let csrf_nombre = opcional("COOKIE_CSRF_NOMBRE").unwrap_or_else(|| "csrf_token".to_string());

    for nombre in [&sesion_nombre, &csrf_nombre] {
        let valido = !nombre.is_empty()
            && nombre.len() <= 64
            && nombre
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if !valido {
            return Err(ConfigError::ValorInvalido {
                variable: "COOKIE_*_NOMBRE",
                motivo: "solo admite letras, números, guiones y guiones bajos (máx. 64)"
                    .to_string(),
            });
        }
    }

    if sesion_nombre == csrf_nombre {
        return Err(ConfigError::ValorInvalido {
            variable: "COOKIE_*_NOMBRE",
            motivo: "las cookies de sesión y CSRF deben tener nombres distintos".to_string(),
        });
    }

    let secure = match opcional("COOKIE_SECURE") {
        None => false,
        Some(texto) => match texto.trim().to_ascii_lowercase().as_str() {
            "true" | "1" => true,
            "false" | "0" => false,
            _ => {
                return Err(ConfigError::ValorInvalido {
                    variable: "COOKIE_SECURE",
                    motivo: "se esperaba true o false".to_string(),
                });
            }
        },
    };

    let samesite = match opcional("COOKIE_SAMESITE") {
        None => SameSiteCookie::Lax,
        Some(texto) => {
            SameSiteCookie::parsear(&texto).ok_or_else(|| ConfigError::ValorInvalido {
                variable: "COOKIE_SAMESITE",
                motivo: "se esperaba lax, strict o none".to_string(),
            })?
        }
    };

    // Los navegadores rechazan SameSite=None si la cookie no es Secure.
    if samesite == SameSiteCookie::None && !secure {
        return Err(ConfigError::ValorInvalido {
            variable: "COOKIE_SAMESITE",
            motivo: "SameSite=None exige COOKIE_SECURE=true".to_string(),
        });
    }

    Ok(CookieConfig {
        sesion_nombre,
        csrf_nombre,
        secure,
        samesite,
    })
}

/// Lee una variable obligatoria y no vacía.
fn requerida(nombre: &'static str) -> Result<String, ConfigError> {
    match env::var(nombre) {
        Ok(valor) if !valor.trim().is_empty() => Ok(valor),
        Ok(_) => Err(ConfigError::ValorInvalido {
            variable: nombre,
            motivo: "no puede estar vacía".to_string(),
        }),
        Err(_) => Err(ConfigError::FaltaVariable(nombre)),
    }
}

/// Lee una variable opcional; devuelve `None` si no existe o está vacía.
fn opcional(nombre: &str) -> Option<String> {
    env::var(nombre)
        .ok()
        .map(|valor| valor.trim().to_string())
        .filter(|valor| !valor.is_empty())
}

/// Parsea un entero sin signo dentro de un rango; si la variable no existe usa
/// el valor por defecto.
fn parsear_u64(nombre: &'static str, defecto: u64, min: u64, max: u64) -> Result<u64, ConfigError> {
    let Some(texto) = opcional(nombre) else {
        return Ok(defecto);
    };
    let valor = texto
        .trim()
        .parse::<u64>()
        .map_err(|_| ConfigError::ValorInvalido {
            variable: nombre,
            motivo: format!("se esperaba un número entero entre {min} y {max}"),
        })?;
    if valor < min || valor > max {
        return Err(ConfigError::ValorInvalido {
            variable: nombre,
            motivo: format!("debe estar entre {min} y {max}"),
        });
    }
    Ok(valor)
}

/// Igual que `parsear_u64` pero para enteros de 32 bits (`u32`).
fn parsear_u32(nombre: &'static str, defecto: u32, min: u32, max: u32) -> Result<u32, ConfigError> {
    let valor = parsear_u64(nombre, u64::from(defecto), u64::from(min), u64::from(max))?;
    u32::try_from(valor).map_err(|_| ConfigError::ValorInvalido {
        variable: nombre,
        motivo: format!("debe estar entre {min} y {max}"),
    })
}

/// Parsea un entero con signo (`i64`) dentro de un rango.
fn parsear_i64(nombre: &'static str, defecto: i64, min: i64, max: i64) -> Result<i64, ConfigError> {
    let Some(texto) = opcional(nombre) else {
        return Ok(defecto);
    };
    let valor = texto
        .trim()
        .parse::<i64>()
        .map_err(|_| ConfigError::ValorInvalido {
            variable: nombre,
            motivo: format!("se esperaba un número entero entre {min} y {max}"),
        })?;
    if valor < min || valor > max {
        return Err(ConfigError::ValorInvalido {
            variable: nombre,
            motivo: format!("debe estar entre {min} y {max}"),
        });
    }
    Ok(valor)
}

/// Convierte `ALLOWED_ORIGIN` (lista separada por comas) en un `Vec<String>`
/// validado.
fn parsear_origenes(texto: &str) -> Result<Vec<String>, ConfigError> {
    let origenes: Vec<String> = texto
        .split(',')
        .map(|origen| origen.trim().to_string())
        .filter(|origen| !origen.is_empty())
        .collect();

    if origenes.is_empty() {
        return Err(ConfigError::ValorInvalido {
            variable: "ALLOWED_ORIGIN",
            motivo: "debe contener al menos un origen".to_string(),
        });
    }

    for origen in &origenes {
        // Un origen CORS válido empieza por http:// o https:// (nunca "*") y
        // debe poder convertirse en una cabecera HTTP válida.
        let es_http = origen.starts_with("http://") || origen.starts_with("https://");
        let es_cabecera_valida = origen.parse::<axum::http::HeaderValue>().is_ok();
        if !es_http || !es_cabecera_valida {
            return Err(ConfigError::ValorInvalido {
                variable: "ALLOWED_ORIGIN",
                motivo: format!(
                    "origen inválido `{origen}`: debe empezar por http:// o https:// y no contener caracteres no permitidos"
                ),
            });
        }
    }

    Ok(origenes)
}

#[cfg(test)]
mod tests {
    //! Tests unitarios: no necesitan base de datos ni variables de entorno.

    use super::*;

    #[test]
    fn acepta_varios_origenes_separados_por_coma() {
        let origenes = parsear_origenes("http://localhost:5173, https://app.ejemplo.com")
            .expect("orígenes válidos");
        assert_eq!(origenes.len(), 2);
        assert_eq!(origenes[1], "https://app.ejemplo.com");
    }

    #[test]
    fn rechaza_origen_comodin_y_textos_invalidos() {
        assert!(parsear_origenes("*").is_err());
        assert!(parsear_origenes("localhost:5173").is_err());
        assert!(parsear_origenes(" , ").is_err());
    }

    #[test]
    fn parsea_politica_samesite_de_cookies() {
        assert_eq!(SameSiteCookie::parsear("lax"), Some(SameSiteCookie::Lax));
        assert_eq!(
            SameSiteCookie::parsear(" STRICT "),
            Some(SameSiteCookie::Strict)
        );
        assert_eq!(SameSiteCookie::parsear("None"), Some(SameSiteCookie::None));
        assert_eq!(SameSiteCookie::parsear("invalida"), None);
    }
}
