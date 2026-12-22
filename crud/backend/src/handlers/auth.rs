//! # Handlers de autenticación
//!
//! - `POST /auth/registro`: crea un usuario (Argon2id), abre sesión y responde
//!   201 con el usuario, la expiración y el token CSRF. El JWT va en cookie
//!   HttpOnly.
//! - `POST /auth/login`: verifica credenciales, emite JWT en cookie HttpOnly y
//!   devuelve usuario + expiración + token CSRF.
//! - `POST /auth/logout`: borra las cookies de sesión y CSRF (204).
//! - `GET /auth/csrf`: devuelve el token CSRF existente o emite uno nuevo.
//! - `GET /auth/perfil`: protegido por el middleware de cookie JWT.
//!
//! ## Seguridad aplicada
//! - El JWT nunca se serializa en el cuerpo de la respuesta: solo viaja en una
//!   cookie `HttpOnly` (inaccesible para JavaScript).
//! - Nunca se devuelve ni se registra `password_hash`.
//! - El login responde el mismo 401 ("Credenciales inválidas") exista o no el
//!   correo, y verifica contra un hash señuelo cuando no existe para reducir
//!   la fuga de información por tiempos de respuesta.
//! - El correo se normaliza a minúsculas.
//! - En login/registro se rota el token CSRF para evitar fijación.

use axum::{Extension, Json, extract::State, http::StatusCode};
use axum_extra::extract::cookie::CookieJar;

use crate::{
    auth::{self, Claims},
    cookies,
    errors::ApiError,
    extractors::ApiJson,
    models::usuario::{
        CrearUsuario, CredencialesUsuario, LoginUsuario, RespuestaCsrf, RespuestaSesion,
        UsuarioPublico,
    },
    state::AppState,
    validation,
};

/// Genera el JWT y el token CSRF, añade ambas cookies al jar y prepara la
/// respuesta JSON de sesión.
fn crear_sesion(
    state: &AppState,
    jar: CookieJar,
    usuario: UsuarioPublico,
) -> Result<(CookieJar, RespuestaSesion), ApiError> {
    let (token, expira_en) = auth::generar_token(&state.config.jwt, usuario.id, &usuario.email)?;
    let csrf_token = cookies::generar_token_csrf();

    let jar = jar
        .add(cookies::cookie_sesion(&state.config, token))
        .add(cookies::cookie_csrf(&state.config, csrf_token.clone()));

    Ok((
        jar,
        RespuestaSesion {
            usuario,
            expira_en,
            csrf_token,
        },
    ))
}

/// `POST /auth/registro` — crea una cuenta y abre sesión (201).
pub async fn registro(
    State(state): State<AppState>,
    jar: CookieJar,
    ApiJson(payload): ApiJson<CrearUsuario>,
) -> Result<(StatusCode, CookieJar, Json<RespuestaSesion>), ApiError> {
    let nombre =
        validation::texto_requerido(&payload.nombre, "nombre", validation::MAX_NOMBRE_USUARIO)?;
    let email = validation::email(&payload.email)?;
    let password = validation::password(&payload.password)?;

    // Argon2id con salt aleatorio: lento a propósito para frenar fuerza bruta.
    let password_hash = auth::hash_password(&password)?;

    // La restricción UNIQUE convierte en 409 un email duplicado sin condiciones
    // de carrera (no hacemos SELECT previo).
    let usuario = sqlx::query_as::<_, UsuarioPublico>(
        "INSERT INTO usuarios (nombre, email, password_hash)
         VALUES ($1, $2, $3)
         RETURNING id, nombre, email, creado_en, actualizado_en",
    )
    .bind(nombre)
    .bind(email)
    .bind(password_hash)
    .fetch_one(&state.pool)
    .await
    .map_err(|error| {
        ApiError::desde_sqlx(error, "Ya existe una cuenta con ese correo electrónico")
    })?;

    let (jar, respuesta) = crear_sesion(&state, jar, usuario)?;

    Ok((StatusCode::CREATED, jar, Json(respuesta)))
}

/// `POST /auth/login` — comprueba credenciales, abre sesión y emite cookies.
pub async fn login(
    State(state): State<AppState>,
    jar: CookieJar,
    ApiJson(payload): ApiJson<LoginUsuario>,
) -> Result<(CookieJar, Json<RespuestaSesion>), ApiError> {
    // En el login no damos errores de validación detallados: cualquier fallo
    // debe responder exactamente "Credenciales inválidas".
    let email = payload.email.trim().to_lowercase();

    let credenciales = if email.is_empty() {
        None
    } else {
        sqlx::query_as::<_, CredencialesUsuario>(
            "SELECT id, nombre, email, password_hash, creado_en, actualizado_en
             FROM usuarios
             WHERE email = $1",
        )
        .bind(&email)
        .fetch_optional(&state.pool)
        .await
        .map_err(ApiError::from)?
    };

    // Si el correo no existe, verificamos contra un hash señuelo para que el
    // tiempo de respuesta sea similar al de un correo real.
    let hash_guardado = credenciales.as_ref().map(|c| c.password_hash.as_str());
    let password_correcta = auth::verificar_password_o_dummy(&payload.password, hash_guardado);

    let Some(credenciales) = credenciales else {
        return Err(ApiError::Unauthorized("Credenciales inválidas".to_string()));
    };

    if !password_correcta {
        return Err(ApiError::Unauthorized("Credenciales inválidas".to_string()));
    }

    let usuario = credenciales.usuario_publico();
    let (jar, respuesta) = crear_sesion(&state, jar, usuario)?;

    Ok((jar, Json(respuesta)))
}

/// `POST /auth/logout` — borra las cookies de sesión y CSRF.
///
/// Es pública (no exige JWT válido) para poder cerrar sesión aunque el token
/// ya haya expirado, pero el middleware CSRF sí exige el token en la cabecera.
pub async fn logout(State(state): State<AppState>, jar: CookieJar) -> (CookieJar, StatusCode) {
    let jar = jar
        .add(cookies::cookie_sesion_eliminada(&state.config))
        .add(cookies::cookie_csrf_eliminada(&state.config));

    (jar, StatusCode::NO_CONTENT)
}

/// `GET /auth/csrf` — devuelve el token CSRF existente o emite uno nuevo.
///
/// No rota un token válido para que varias pestañas puedan compartirlo sin
/// pisarse. El frontend lo pide antes de su primera petición mutante.
pub async fn csrf(
    State(state): State<AppState>,
    jar: CookieJar,
) -> (CookieJar, Json<RespuestaCsrf>) {
    if let Some(token) = jar
        .get(&state.config.cookies.csrf_nombre)
        .map(|cookie| cookie.value().to_string())
        .filter(|valor| !valor.is_empty())
    {
        return (jar, Json(RespuestaCsrf { csrf_token: token }));
    }

    let token = cookies::generar_token_csrf();
    let jar = jar.add(cookies::cookie_csrf(&state.config, token.clone()));

    (jar, Json(RespuestaCsrf { csrf_token: token }))
}

/// `GET /auth/perfil` — datos del usuario autenticado.
pub async fn perfil(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<UsuarioPublico>, ApiError> {
    let usuario_id = claims.usuario_id()?;

    let usuario = sqlx::query_as::<_, UsuarioPublico>(
        "SELECT id, nombre, email, creado_en, actualizado_en
         FROM usuarios
         WHERE id = $1",
    )
    .bind(usuario_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(ApiError::from)?
    .ok_or_else(|| {
        // El token era válido pero la cuenta fue borrada: hay que reloguearse.
        ApiError::Unauthorized("La cuenta asociada al token ya no existe".to_string())
    })?;

    Ok(Json(usuario))
}
