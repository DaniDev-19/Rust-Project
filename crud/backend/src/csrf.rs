//! # Middleware de protección CSRF
//!
//! Al autenticar con cookies, el navegador las envía automáticamente en
//! cualquier petición al mismo dominio. Para evitar que un sitio malicioso
//! ejecute acciones en nombre del usuario aplicamos el patrón
//! **double-submit cookie**:
//!
//! 1. El cliente obtiene un token en `GET /auth/csrf` (cookie + JSON).
//! 2. En cada petición mutante (`POST`, `PATCH`, `DELETE`) envía el mismo valor
//!    en la cabecera `X-CSRF-Token`.
//! 3. Este middleware exige que cookie y cabecera existan y coincidan
//!    (comparación en tiempo constante). Si no, responde
//!    `403 CSRF_INVALIDO`.
//!
//! Además, si la petición trae cabecera `Origin`, debe pertenecer a
//! `ALLOWED_ORIGIN` (defensa en profundidad). Las peticiones seguras
//! (`GET`, `HEAD`, `OPTIONS`) no necesitan token.

use axum::{
    extract::{Request, State},
    http::{HeaderMap, Method, header::ORIGIN},
    middleware::Next,
    response::Response,
};
use axum_extra::extract::cookie::CookieJar;

use crate::{cookies, errors::ApiError, state::AppState};

/// Cabecera donde el cliente envía el token CSRF.
pub const CABECERA_CSRF: &str = "x-csrf-token";

/// Middleware que valida CSRF en todos los métodos mutantes.
pub async fn exigir_csrf(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let metodo = request.method().clone();
    if matches!(metodo, Method::GET | Method::HEAD | Method::OPTIONS) {
        return Ok(next.run(request).await);
    }

    validar_origen(request.headers(), &state)?;

    let jar = CookieJar::from_headers(request.headers());
    let token_cookie = jar
        .get(&state.config.cookies.csrf_nombre)
        .map(|cookie| cookie.value())
        .unwrap_or_default();
    let token_cabecera = request
        .headers()
        .get(CABECERA_CSRF)
        .and_then(|valor| valor.to_str().ok())
        .unwrap_or_default();

    if token_cookie.is_empty()
        || token_cabecera.is_empty()
        || !cookies::tokens_iguales(token_cookie, token_cabecera)
    {
        return Err(ApiError::CsrfInvalido(
            "Falta el token CSRF o no coincide con la cookie".to_string(),
        ));
    }

    Ok(next.run(request).await)
}

/// Si la petición incluye `Origin`, debe estar entre los orígenes permitidos.
fn validar_origen(cabeceras: &HeaderMap, state: &AppState) -> Result<(), ApiError> {
    let Some(origen) = cabeceras.get(ORIGIN) else {
        // Clientes no navegador (curl, tests) pueden no enviar Origin; el
        // double-submit cookie sigue siendo obligatorio.
        return Ok(());
    };

    let origen = origen
        .to_str()
        .map_err(|_| ApiError::CsrfInvalido("Cabecera Origin inválida".to_string()))?;

    let permitido = state
        .config
        .allowed_origins
        .iter()
        .any(|permitido| permitido == origen);

    if permitido {
        Ok(())
    } else {
        Err(ApiError::CsrfInvalido(
            "El origen de la petición no está permitido".to_string(),
        ))
    }
}
