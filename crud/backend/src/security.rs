//! # Capas de seguridad y observabilidad (tower / tower-http)
//!
//! Axum es una capa fina sobre `tower`. Cada `.layer(...)` envuelve el router
//! con un middleware que puede leer/modificar la petición o la respuesta.
//!
//! ## Orden de las capas
//! En axum, **la última capa añadida es la más externa** (la primera que ve la
//! petición y la última que ve la respuesta). En [`aplicar_capas`] el orden de
//! dentro hacia fuera es:
//!
//! 1. `DefaultBodyLimit` (axum): corta cuerpos de más de 64 KB con 413.
//! 2. `TimeoutLayer` (tower-http): responde 408 si el handler tarda > 10 s.
//! 3. `GovernorLayer` (tower-governor): rate limit global por IP (429).
//! 4. `CatchPanicLayer` (tower-http): convierte un panic en 500.
//! 5. Cabeceras de seguridad (`SetResponseHeaderLayer`): se añaden a TODAS las
//!    respuestas, incluidos los 429/408/500 anteriores.
//! 6. `TraceLayer`: logs de cada petición con método, ruta, estado y duración.
//! 7. `CorsLayer`: el más externo para responder los preflight `OPTIONS` y
//!    añadir cabeceras CORS también a las respuestas de error.
//!
//! ## Conceptos de Rust
//! - **Genéricos (`<S>`)**: `Router<S>` es un router cuyo estado aún no se ha
//!   fijado; `aplicar_rate_limit` funciona con cualquier estado `S`.
//! - **Closures**: `|error| match error { ... }` es una función anónima que
//!   tower-governor llama cuando se supera el límite.
//! - **`.into_response()`**: convierte un valor que implementa `IntoResponse`
//!   (como `ApiError`) en un `Response` de axum.

use std::time::Duration;

use axum::{
    Router,
    extract::DefaultBodyLimit,
    http::{HeaderName, HeaderValue, Method, StatusCode, header::CONTENT_TYPE},
    response::IntoResponse,
};
use tower_governor::{GovernorLayer, governor::GovernorConfigBuilder};
use tower_http::{
    catch_panic::CatchPanicLayer, cors::CorsLayer, set_header::SetResponseHeaderLayer,
    timeout::TimeoutLayer, trace::TraceLayer,
};

use crate::{config::Config, errors::ApiError};

/// Tamaño máximo del cuerpo de una petición: 64 KiB.
pub const MAX_BODY_BYTES: usize = 64 * 1024;

/// Tiempo máximo de procesamiento de una petición: 10 segundos.
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

/// Aplica todas las capas de seguridad/observabilidad al router de la API.
pub fn aplicar_capas(router: Router, config: &Config) -> Router {
    // 1. Límite de tamaño del cuerpo (lo consumen los extractores de axum).
    let router = router.layer(DefaultBodyLimit::max(MAX_BODY_BYTES));

    // 2. Timeout de peticiones. `with_status_code` permite fijar el 408
    //    (Request Timeout) que verá el cliente.
    let router = router.layer(TimeoutLayer::with_status_code(
        StatusCode::REQUEST_TIMEOUT,
        REQUEST_TIMEOUT,
    ));

    // 3. Rate limiting global por IP.
    let router = aplicar_rate_limit(
        router,
        config.rate_limit_global_por_segundo,
        config.rate_limit_global_burst,
    );

    // 4. Panics -> 500 controlado (sin tumbar la tarea).
    let router = router.layer(CatchPanicLayer::new());

    // 5. Cabeceras de seguridad (van por fuera de 2, 3 y 4 para aplicarse a
    //    sus respuestas de error).
    let router = aplicar_cabeceras_seguridad(router);

    // 6. Trazas/logs de peticiones.
    let router = router.layer(TraceLayer::new_for_http());

    // 7. CORS (el más externo).
    router.layer(capa_cors(&config.allowed_origins))
}

/// Añade una capa de rate limiting por IP con `tower-governor`.
///
/// Se usa dos veces: de forma global y de forma más estricta en `/auth/*`
/// (para frenar ataques de fuerza bruta al login). `tower-governor` obtiene la
/// IP del cliente desde `ConnectInfo<SocketAddr>`, que axum añade cuando se
/// sirve con `into_make_service_with_connect_info`.
pub fn aplicar_rate_limit<S>(router: Router<S>, por_segundo: u64, burst: u32) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let mut constructor = GovernorConfigBuilder::default();
    // Ojo: `per_second(n)` de tower-governor fija el periodo entre tokens, es
    // decir, un token cada `n` segundos. Para expresar "n peticiones por
    // segundo" hay que usar el periodo inverso (5/s => un token cada 200 ms).
    constructor
        .period(periodo_entre_tokens(por_segundo))
        .burst_size(burst);

    let Some(configuracion) = constructor.finish() else {
        // Config::from_env ya exige valores >= 1, así que no debería ocurrir.
        tracing::error!("Configuración de rate limit inválida; se omite la capa");
        return router;
    };

    // Personalizamos la respuesta 429 para que también sea JSON.
    let capa = GovernorLayer::new(configuracion).error_handler(|error| match error {
        tower_governor::GovernorError::TooManyRequests { wait_time, .. } => {
            ApiError::TooManyRequests(wait_time).into_response()
        }
        otro => ApiError::Internal(format!("Error en rate limit: {otro}")).into_response(),
    });

    router.layer(capa)
}

/// Periodo que debe pasar entre dos tokens para una tasa de N por segundo.
fn periodo_entre_tokens(por_segundo: u64) -> Duration {
    Duration::from_nanos(1_000_000_000 / por_segundo.max(1))
}

/// Aplica cabeceras de seguridad a todas las respuestas.
fn aplicar_cabeceras_seguridad(router: Router) -> Router {
    // Evita que el navegador "adivine" el tipo de contenido.
    let router = con_cabecera(router, "x-content-type-options", "nosniff");
    // No permitir que la API se incruste en iframes.
    let router = con_cabecera(router, "x-frame-options", "DENY");
    // No enviar la URL de origen al navegar fuera.
    let router = con_cabecera(router, "referrer-policy", "no-referrer");
    // Como la API solo devuelve JSON, bloqueamos cualquier carga de recursos.
    let router = con_cabecera(
        router,
        "content-security-policy",
        "default-src 'none'; frame-ancestors 'none'",
    );
    // Las respuestas con datos autenticados no deben cachearse.
    let router = con_cabecera(router, "cache-control", "no-store");
    // Desactivar permisos del navegador que la API no necesita.
    let router = con_cabecera(
        router,
        "permissions-policy",
        "camera=(), microphone=(), geolocation=()",
    );
    // Nota: HSTS (`strict-transport-security`) no se añade aquí porque exige
    // HTTPS y en desarrollo local se sirve por HTTP; en producción conviene
    // añadirlo en el proxy inverso.
    router
}

fn con_cabecera(router: Router, nombre: &'static str, valor: &'static str) -> Router {
    router.layer(SetResponseHeaderLayer::overriding(
        HeaderName::from_static(nombre),
        HeaderValue::from_static(valor),
    ))
}

/// Construye el CORS a partir de los orígenes configurados.
///
/// - Solo los orígenes de `ALLOWED_ORIGIN` (nunca `*`).
/// - `allow_credentials(true)` para que el navegador envíe las cookies HttpOnly
///   (la cookie de sesión y la de CSRF).
/// - Solo los métodos que usa la API.
/// - Solo las cabeceras `Content-Type` y `X-CSRF-Token`; `Authorization` ya no
///   se usa porque el JWT viaja en la cookie.
fn capa_cors(origenes: &[String]) -> CorsLayer {
    let permitidos: Vec<HeaderValue> = origenes
        .iter()
        .filter_map(|origen| origen.parse::<HeaderValue>().ok())
        .collect();

    CorsLayer::new()
        .allow_origin(permitidos)
        .allow_credentials(true)
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE])
        .allow_headers([
            CONTENT_TYPE,
            HeaderName::from_static(crate::csrf::CABECERA_CSRF),
        ])
        .max_age(Duration::from_secs(600))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn convierte_tasa_por_segundo_en_periodo_entre_tokens() {
        assert_eq!(periodo_entre_tokens(1), Duration::from_secs(1));
        assert_eq!(periodo_entre_tokens(5), Duration::from_millis(200));
        assert_eq!(periodo_entre_tokens(1000), Duration::from_millis(1));
        // La configuración impide 0, pero la función tampoco debe dividir por 0.
        assert_eq!(periodo_entre_tokens(0), Duration::from_secs(1));
    }
}
