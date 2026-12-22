//! # Autenticación: contraseñas y JWT
//!
//! Aquí viven las dos piezas de la autenticación:
//!
//! 1. **Contraseñas con Argon2id** (`argon2`): nunca se guarda la contraseña en
//!    claro. Se genera un hash con salt aleatorio y se almacena la cadena PHC
//!    resultante. Para verificar, Argon2 recalcula el hash con el mismo salt.
//! 2. **Tokens JWT HS256** (`jsonwebtoken`): tras el login/registro el token
//!    firmado viaja en una cookie `HttpOnly` (ver `cookies.rs`). En cada
//!    petición protegida el middleware [`exigir_token`] lee el JWT de la cookie
//!    y valida la firma, la expiración y el emisor. JavaScript nunca puede leer
//!    la cookie de sesión.
//!
//! ## Conceptos de Rust
//! - **`OnceLock`**: inicialización perezosa y segura entre hilos. La usamos
//!   para calcular una única vez un hash "señuelo" y mitigar ataques de timing
//!   (ver [`verificar_password_o_dummy`]).
//! - **Middleware como función**: `exigir_token` recibe la petición, la
//!   inspecciona, guarda los `Claims` en `request.extensions_mut()` y llama a
//!   `next.run(request).await` para continuar al handler.
//! - **Extensiones de petición**: un mapa tipado (`TypeMap`) donde podemos
//!   guardar datos para que los handlers los lean con `Extension<Claims>`.

use std::sync::OnceLock;

use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use axum_extra::extract::cookie::CookieJar;
use chrono::{DateTime, Duration, Utc};
use jsonwebtoken::{
    Algorithm, DecodingKey, EncodingKey, Header, TokenData, Validation, decode, encode,
};
use serde::{Deserialize, Serialize};

use crate::{config::JwtConfig, errors::ApiError, state::AppState};

/// Emisor (`iss`) que firmamos y exigimos en los tokens.
pub const EMISOR: &str = "backend-crud";

/// Datos que viajan dentro del JWT.
///
/// El estándar JWT usa nombres cortos para sus claims registrados:
/// - `sub`: sujeto (aquí el id del usuario como texto).
/// - `iat`: fecha de emisión (Unix timestamp en segundos).
/// - `exp`: fecha de expiración (Unix timestamp en segundos).
/// - `iss`: emisor del token.
///
/// Añadimos `email` como claim propio para mostrarlo sin consultar la BD.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub email: String,
    pub iat: i64,
    pub exp: i64,
    pub iss: String,
}

impl Claims {
    /// Convierte `sub` en el id numérico del usuario.
    pub fn usuario_id(&self) -> Result<i64, ApiError> {
        self.sub
            .parse::<i64>()
            .map_err(|_| ApiError::Unauthorized("Token inválido".to_string()))
    }
}

/// Genera el hash Argon2id de una contraseña ya validada.
///
/// `argon2.hash_password` usa parámetros por defecto recomendados
/// (Argon2id v19) y genera un salt aleatorio seguro gracias a la feature
/// `getrandom`. El resultado es una cadena tipo:
/// `$argon2id$v=19$m=19456,t=2,p=1$<salt>$<hash>`
pub fn hash_password(password: &str) -> Result<String, ApiError> {
    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|hash| hash.to_string())
        .map_err(|error| ApiError::Internal(format!("Error al hashear contraseña: {error}")))
}

/// Verifica una contraseña contra un hash PHC almacenado.
///
/// Devuelve `false` si el hash guardado está corrupto en lugar de tumbar la
/// petición; el detalle se registra en logs.
pub fn verificar_password(password: &str, hash_guardado: &str) -> bool {
    let hash = match PasswordHash::new(hash_guardado) {
        Ok(hash) => hash,
        Err(error) => {
            tracing::error!(error = %error, "Hash de contraseña inválido en la base de datos");
            return false;
        }
    };

    Argon2::default()
        .verify_password(password.as_bytes(), &hash)
        .is_ok()
}

/// Verifica la contraseña aunque el usuario no exista.
///
/// Si el correo no está registrado pasamos `hash_guardado = None` y hacemos la
/// misma verificación Argon2 contra un hash señuelo. Así el tiempo de
/// respuesta es parecido tanto si el usuario existe como si no, dificultando
/// que un atacante descubra correos registrados midiendo tiempos.
pub fn verificar_password_o_dummy(password: &str, hash_guardado: Option<&str>) -> bool {
    static HASH_SEÑUELO: OnceLock<String> = OnceLock::new();

    let hash = hash_guardado.unwrap_or_else(|| {
        HASH_SEÑUELO
            .get_or_init(|| hash_password("contraseña-señuelo-sin-uso-real").unwrap_or_default())
            .as_str()
    });

    verificar_password(password, hash)
}

/// Crea un JWT firmado con HS256 y devuelve también la fecha de expiración.
pub fn generar_token(
    config: &JwtConfig,
    usuario_id: i64,
    email: &str,
) -> Result<(String, DateTime<Utc>), ApiError> {
    let ahora = Utc::now();
    // `try_minutes` devuelve Option para no entrar en pánico con valores enormes;
    // Config ya valida el rango, pero evitamos cualquier panic.
    let duracion = Duration::try_minutes(config.expiracion_minutos)
        .ok_or_else(|| ApiError::Internal("JWT_EXPIRACION_MINUTOS fuera de rango".to_string()))?;
    let expira_en = ahora + duracion;

    let claims = Claims {
        sub: usuario_id.to_string(),
        email: email.to_string(),
        iat: ahora.timestamp(),
        exp: expira_en.timestamp(),
        iss: EMISOR.to_string(),
    };

    // La clave de firma se crea a partir de los bytes del secreto. En
    // jsonwebtoken 12 ambas funciones devuelven `Result`.
    let clave = EncodingKey::from_secret(config.secreto.as_bytes())
        .map_err(|error| ApiError::Internal(format!("JWT_SECRET inválido: {error}")))?;

    let token = encode(&Header::new(Algorithm::HS256), &claims, &clave)
        .map_err(|error| ApiError::Internal(format!("No se pudo firmar el JWT: {error}")))?;

    Ok((token, expira_en))
}

/// Construye las reglas de validación del token.
///
/// Fijamos explícitamente el algoritmo permitido (`HS256`) para evitar ataques
/// de confusión de algoritmo; exigimos que existan `exp`, `iss` y `sub`; y
/// aceptamos únicamente nuestro emisor.
fn validacion_jwt() -> Validation {
    let mut validacion = Validation::new(Algorithm::HS256);
    // Tolerancia de 30 s por posibles desfases de reloj entre servidores.
    validacion.leeway = 30;
    validacion.set_issuer(&[EMISOR]);
    validacion.set_required_spec_claims(&["exp", "iss", "sub"]);
    validacion
}

/// Verifica la firma y las claims de un token; devuelve sus `Claims`.
///
/// Cualquier fallo (firma incorrecta, token caducado, formato raro, `sub` no
/// numérico) se convierte en un 401 genérico para no dar pistas al atacante.
pub fn validar_token(config: &JwtConfig, token: &str) -> Result<Claims, ApiError> {
    let clave = DecodingKey::from_secret(config.secreto.as_bytes())
        .map_err(|error| ApiError::Internal(format!("JWT_SECRET inválido: {error}")))?;

    let datos: TokenData<Claims> = decode(token, &clave, &validacion_jwt()).map_err(|error| {
        tracing::debug!(error = %error, "JWT rechazado");
        ApiError::Unauthorized("Token inválido o expirado".to_string())
    })?;

    // Verificamos además que `sub` sea convertible a i64 (id de usuario).
    datos.claims.usuario_id()?;

    Ok(datos.claims)
}

/// Extrae el JWT de la cookie HttpOnly de sesión.
fn extraer_token_cookie<'a>(jar: &'a CookieJar, nombre: &str) -> Result<&'a str, ApiError> {
    jar.get(nombre)
        .map(|cookie| cookie.value())
        .filter(|valor| !valor.is_empty())
        .ok_or_else(|| ApiError::Unauthorized("No hay una sesión activa".to_string()))
}

/// Middleware que protege las rutas privadas.
///
/// Flujo:
/// 1. Lee el JWT de la cookie HttpOnly (nunca de JavaScript).
/// 2. Valida el JWT (`validar_token`).
/// 3. Inserta los `Claims` en las extensiones de la petición para que el
///    handler los lea con `Extension<Claims>`.
/// 4. Continúa con `next.run(peticion).await`.
pub async fn exigir_token(
    State(state): State<AppState>,
    mut peticion: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let jar = CookieJar::from_headers(peticion.headers());
    let token = extraer_token_cookie(&jar, &state.config.cookies.sesion_nombre)?;
    let claims = validar_token(&state.config.jwt, token)?;

    // `extensions_mut()` es un mapa de tipos: guardamos `Claims` y el handler lo
    // recupera pidiendo `Extension<Claims>`.
    peticion.extensions_mut().insert(claims);

    Ok(next.run(peticion).await)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config_prueba(minutos: i64) -> JwtConfig {
        JwtConfig {
            secreto: "secreto-de-prueba-con-mas-de-32-caracteres-1234".to_string(),
            expiracion_minutos: minutos,
        }
    }

    #[test]
    fn hash_y_verificacion_de_password() {
        let hash = hash_password("mi-password-segura").expect("hash");
        assert!(verificar_password("mi-password-segura", &hash));
        assert!(!verificar_password("otra-password", &hash));
    }

    #[test]
    fn token_valido_conserva_las_claims() {
        let config = config_prueba(60);
        let (token, _expira) = generar_token(&config, 42, "ana@ejemplo.com").expect("token");
        let claims = validar_token(&config, &token).expect("claims");
        assert_eq!(claims.usuario_id().unwrap(), 42);
        assert_eq!(claims.email, "ana@ejemplo.com");
        assert_eq!(claims.iss, EMISOR);
    }

    #[test]
    fn token_con_firma_de_otro_secreto_es_rechazado() {
        let config = config_prueba(60);
        let (token, _) = generar_token(&config, 1, "a@b.com").expect("token");
        let otro = JwtConfig {
            secreto: "otro-secreto-distinto-con-mas-de-32-caracteres".to_string(),
            expiracion_minutos: 60,
        };
        assert!(validar_token(&otro, &token).is_err());
    }

    #[test]
    fn token_expirado_es_rechazado() {
        // -1 minuto queda fuera del leeway de 30 s, así que debe caducar.
        let config = config_prueba(-1);
        let (token, _) = generar_token(&config, 1, "a@b.com").expect("token");
        assert!(validar_token(&config_prueba(60), &token).is_err());
    }
}
