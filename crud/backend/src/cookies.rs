//! # Cookies de sesión y CSRF
//!
//! Centraliza la construcción y eliminación de las dos cookies que usa la API:
//! - **Sesión** (`sesion` por defecto): contiene el JWT y es `HttpOnly`, así que
//!   JavaScript nunca puede leerla (mitiga el robo de tokens por XSS).
//! - **CSRF** (`csrf_token` por defecto): token aleatorio para el patrón
//!   *double-submit cookie*. También es `HttpOnly`; el frontend recibe su valor
//!   por JSON desde `/auth/csrf` o login/registro y lo reenvía en la cabecera
//!   `X-CSRF-Token`.
//!
//! Ambas comparten `Path=/`, `Secure` y `SameSite` según la configuración.
//! No se define `Domain`, de modo que son cookies *host-only*.

use axum_extra::extract::cookie::{Cookie, SameSite};
use rand::RngCore;
use time::Duration;

use crate::config::{Config, SameSiteCookie};

/// Longitud en bytes del token CSRF (se codifica en hexadecimal: 64 chars).
const BYTES_TOKEN_CSRF: usize = 32;

fn samesite(config: &Config) -> SameSite {
    match config.cookies.samesite {
        SameSiteCookie::Lax => SameSite::Lax,
        SameSiteCookie::Strict => SameSite::Strict,
        SameSiteCookie::None => SameSite::None,
    }
}

fn duracion_sesion(config: &Config) -> Duration {
    Duration::minutes(config.jwt.expiracion_minutos)
}

fn construir(config: &Config, nombre: String, valor: String, max_age: Duration) -> Cookie<'static> {
    Cookie::build((nombre, valor))
        .http_only(true)
        .secure(config.cookies.secure)
        .same_site(samesite(config))
        .path("/")
        .max_age(max_age)
        .build()
}

/// Cookie de sesión con el JWT y `Max-Age` igual a la expiración del token.
pub fn cookie_sesion(config: &Config, token: String) -> Cookie<'static> {
    construir(
        config,
        config.cookies.sesion_nombre.clone(),
        token,
        duracion_sesion(config),
    )
}

/// Cookie de sesión caducada para borrarla en el logout.
pub fn cookie_sesion_eliminada(config: &Config) -> Cookie<'static> {
    construir(
        config,
        config.cookies.sesion_nombre.clone(),
        String::new(),
        Duration::ZERO,
    )
}

/// Cookie CSRF con su `Max-Age`.
pub fn cookie_csrf(config: &Config, token: String) -> Cookie<'static> {
    construir(
        config,
        config.cookies.csrf_nombre.clone(),
        token,
        duracion_sesion(config),
    )
}

/// Cookie CSRF caducada para borrarla en el logout.
pub fn cookie_csrf_eliminada(config: &Config) -> Cookie<'static> {
    construir(
        config,
        config.cookies.csrf_nombre.clone(),
        String::new(),
        Duration::ZERO,
    )
}

/// Genera un token CSRF criptográficamente aleatorio (32 bytes en hex).
pub fn generar_token_csrf() -> String {
    let mut bytes = [0u8; BYTES_TOKEN_CSRF];
    rand::rng().fill_bytes(&mut bytes);
    let mut salida = String::with_capacity(BYTES_TOKEN_CSRF * 2);
    for byte in bytes {
        use std::fmt::Write;
        // Escribir en un String nunca falla.
        let _ = write!(salida, "{byte:02x}");
    }
    salida
}

/// Compara dos tokens en tiempo constante (evita fugas por temporización).
pub fn tokens_iguales(a: &str, b: &str) -> bool {
    let a = a.as_bytes();
    let b = b.as_bytes();

    if a.len() != b.len() {
        return false;
    }

    let mut diferencia = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diferencia |= x ^ y;
    }

    diferencia == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_csrf_tiene_entropia_y_longitud_correctas() {
        let uno = generar_token_csrf();
        let dos = generar_token_csrf();
        assert_eq!(uno.len(), 64);
        assert!(uno.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(uno, dos);
    }

    #[test]
    fn comparacion_detecta_iguales_y_distintos() {
        assert!(tokens_iguales("abc123", "abc123"));
        assert!(!tokens_iguales("abc123", "abc124"));
        assert!(!tokens_iguales("abc", "abcd"));
        assert!(!tokens_iguales("", "a"));
    }
}
