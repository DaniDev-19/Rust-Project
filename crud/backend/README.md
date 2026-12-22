# Backend CRUD en Rust (axum + sqlx + SeaORM + JWT en cookies HttpOnly)

API REST en Rust para gestionar **notas** y **productos**, con autenticación JWT
en cookies `HttpOnly`, protección CSRF, validación, rate limiting y
documentación didáctica en cada archivo del código.

> El frontend está en `../frontend/` y consume esta API con cookies y CSRF.

## Índice

1. [Requisitos](#requisitos)
2. [Puesta en marcha](#puesta-en-marcha)
3. [Estructura del proyecto](#estructura-del-proyecto)
4. [Cómo funciona el sistema de módulos de Rust](#cómo-funciona-el-sistema-de-módulos-de-rust)
5. [Recorrido de una petición](#recorrido-de-una-petición)
6. [Librerías utilizadas](#librerías-utilizadas)
7. [Variables de entorno](#variables-de-entorno)
8. [Endpoints](#endpoints)
9. [Autenticación con cookies y CSRF](#autenticación-con-cookies-y-csrf)
10. [Ejemplos con curl](#ejemplos-con-curl)
11. [Formato de errores](#formato-de-errores)
12. [Seguridad aplicada](#seguridad-aplicada)
13. [Migraciones](#migraciones)
14. [Añadir un endpoint nuevo](#añadir-un-endpoint-nuevo)
15. [Pruebas y calidad](#pruebas-y-calidad)
16. [Notas para el frontend](#notas-para-el-frontend)

---

## Requisitos

- Rust estable (probado con `rustc 1.100.1`; el proyecto usa `edition = "2024"`).
- PostgreSQL 13+.

## Puesta en marcha

```bash
cd crud/backend

# 1. Configura las variables de entorno
cp .env.example .env
# Edita .env y pon un JWT_SECRET real (mínimo 32 caracteres):
#   openssl rand -hex 32

# 2. Crea la base de datos (si no existe)
createdb notas_db   # o: psql -c "CREATE DATABASE notas_db;"

# 3. Arranca el servidor (las migraciones se aplican solas al iniciar)
cargo run
# API lista en http://127.0.0.1:3001
```

Comprueba que responde:

```bash
curl http://127.0.0.1:3001/health
# {"estado":"ok","base_datos":"ok"}
```

## Estructura del proyecto

```text
backend/
├── Cargo.toml                 # Dependencias y features (comentadas)
├── .env.example               # Plantilla de variables de entorno
├── .gitignore                 # Ignora /target y .env
├── README.md                  # Este archivo
├── migrations/
│   ├── 0001_init.sql          # Tablas notas y productos
│   └── 0002_usuarios.sql      # Tabla usuarios (login/JWT)
└── src/
    ├── main.rs                # Arranque: config, logs, estado, router, serve, shutdown
    ├── config.rs              # Lectura/validación de variables de entorno (incl. cookies)
    ├── state.rs               # AppState: pool de sqlx compartido con SeaORM
    ├── errors.rs              # ApiError -> respuestas JSON + mapeo de errores SQL
    ├── validation.rs          # Validaciones (longitudes, SKU, email, precios...)
    ├── extractors.rs          # ApiJson / ApiPath / ApiQuery con errores JSON
    ├── auth.rs                # Argon2id + JWT HS256 + middleware exigir_token (lee cookie)
    ├── cookies.rs             # Cookies HttpOnly de sesión/CSRF y token CSRF aleatorio
    ├── csrf.rs                # Middleware CSRF (double-submit cookie + Origin)
    ├── security.rs            # Capas tower: CORS con credenciales, rate limit, timeout...
    ├── routes/
    │   ├── mod.rs             # Une routers públicos y protegidos + CSRF + fallbacks
    │   ├── salud.rs           # GET /health
    │   ├── auth.rs            # POST /auth/registro, /auth/login
    │   ├── notas.rs           # /notas y /notas/{id}
    │   └── productos.rs       # /productos y /productos/{id}
    ├── handlers/
    │   ├── mod.rs             # Fallbacks 404/405 JSON
    │   ├── salud.rs           # Handler de /health
    │   ├── auth.rs            # Registro, login, logout, CSRF y perfil
    │   ├── notas.rs           # CRUD de notas (sqlx, SQL explícito)
    │   └── productos.rs       # CRUD de productos (SeaORM)
    └── models/
        ├── mod.rs             # Declara los modelos
        ├── nota.rs            # Nota, CrearNota, ActualizarNota
        ├── producto.rs        # Entidad SeaORM + CrearProducto, ActualizarProducto
        ├── usuario.rs         # UsuarioPublico, DTOs de auth (sesión y CSRF)
        └── paginacion.rs      # ?limite=&offset= con límites
```

Cada carpeta contiene todos sus archivos, incluido su `mod.rs` (el archivo que
declara los submódulos). No hay pares `foo.rs` + `foo/` sueltos que parezcan
duplicados: la estructura queda agrupada por responsabilidad.

## Cómo funciona el sistema de módulos de Rust

- En `src/main.rs`, la línea `mod routes;` le dice al compilador que compile
  `src/routes/mod.rs` (o, alternativamente, `src/routes.rs`) como el módulo
  `crate::routes`.
- En `src/routes/mod.rs`, `pub mod notas;` le dice que busque
  `src/routes/notas.rs` y lo exponga como `crate::routes::notas`.
- Una carpeta con submódulos necesita un archivo que los declare dentro de
  ella: `mod.rs` (estilo clásico) o un `routes.rs` hermano de la carpeta
  (estilo Rust 2018). Elegimos `mod.rs` para que todo lo de rutas viva dentro de
  `routes/` y no queden archivos y carpetas con el mismo nombre.
- Visibilidad: `pub` expone un item fuera del módulo; sin `pub` solo es
  visible dentro del módulo y sus hijos.
- En los `use`, `crate::` se refiere a la raíz del proyecto actual.

Ejemplo real de este proyecto:

```rust
// src/main.rs
mod routes;        // -> src/routes/mod.rs

// src/routes/mod.rs
pub mod notas;     // -> src/routes/notas.rs

// src/routes/notas.rs
use crate::{handlers, state::AppState}; // handlers -> src/handlers/mod.rs
```

## Recorrido de una petición

```text
Cliente (navegador)
  │  POST /notas
  │  Cookie: sesion=<jwt>; csrf_token=<token>
  │  X-CSRF-Token: <token>
  │  Content-Type: application/json
  ▼
CorsLayer            → preflight OPTIONS, credenciales y cabeceras CORS
TraceLayer           → log de la petición/duración
Cabeceras seguridad  → nosniff, X-Frame-Options, CSP, Cache-Control...
CatchPanicLayer      → si algo entra en pánico se responde 500
GovernorLayer        → rate limit global por IP (429 si se excede)
Auth rate limit      → solo /auth/registro y /auth/login (más estricto)
TimeoutLayer         → 408 si tarda más de 10 s
DefaultBodyLimit     → 413 si el cuerpo supera 64 KB
Router
  ├─ CSRF (métodos mutantes) → Origin permitido + cookie/header coinciden
  ├─ ruta pública o protegida (.route_layer(exigir_token) lee la cookie sesion)
  ├─ extractores: State, Extension<Claims>, ApiPath, ApiJson...
  └─ handler → ApiError (si falla) o Json<T> (si va bien)
```

Los métodos seguros (`GET`, `HEAD`, `OPTIONS`) no necesitan token CSRF. El
resto (`POST`, `PATCH`, `DELETE`) pasan siempre por `csrf::exigir_csrf`.

## Librerías utilizadas

| Crate | Para qué sirve en este proyecto |
|---|---|
| `axum` 0.8 | Framework HTTP: routers, handlers, extractores, `serve`. |
| `axum-extra` | Extracción y construcción de cookies (`CookieJar`, `Cookie`) con feature `cookie`. |
| `tokio` | Runtime asíncrono (`#[tokio::main]`, `TcpListener`, señales, `select!`). |
| `tower-http` | Capas HTTP: CORS, trazas, timeout, cabeceras de seguridad, catch-panic. |
| `tower-governor` | Rate limiting por IP con algoritmo de *token bucket*. |
| `serde` | Serializar/deserializar JSON (`Serialize`, `Deserialize`, `#[serde(...)]`). |
| `sqlx` | SQL explícito con binds `$1`, `FromRow`, pool de conexiones y migraciones. |
| `sea-orm` | ORM para productos (`Entity`, `Column`, `ActiveModel`). |
| `argon2` | Hash seguro de contraseñas (Argon2id con salt aleatorio). |
| `jsonwebtoken` | Firmar/verificar JWT HS256 (backend `rust_crypto`, sin OpenSSL). |
| `chrono` | Fechas UTC (`DateTime<Utc>`) compatibles con PostgreSQL y serde. |
| `time` | Duraciones `Max-Age` y atributos de las cookies. |
| `rand` | Generación del token CSRF criptográficamente aleatorio. |
| `tracing` / `tracing-subscriber` | Logs estructurados filtrados por `RUST_LOG`. |
| `dotenvy` | Carga el archivo `.env` en variables de entorno. |
| `thiserror` | Implementar `Error`/`Display` fácilmente con `#[derive(Error)]`. |

**sqlx y SeaORM a la vez**: las notas y usuarios usan `sqlx` (SQL visible), los
productos usan SeaORM (entidades). Para no abrir dos pools, `AppState` crea un
`sqlx::PgPool` y se lo entrega a SeaORM con
`SqlxPostgresConnector::from_sqlx_postgres_pool(pool.clone())`. Las migraciones
las ejecuta sqlx al arrancar.

## Variables de entorno

| Variable | Obligatoria | Por defecto | Descripción |
|---|---|---|---|
| `DATABASE_URL` | Sí | — | Cadena de conexión PostgreSQL. |
| `SERVER_ADDR` | No | `127.0.0.1:3001` | Dirección de escucha. |
| `ALLOWED_ORIGIN` | No | `http://localhost:5173` | Orígenes CORS y de `Origin` permitidos, separados por comas. |
| `RUST_LOG` | No | `info,backend=debug` | Filtro de logs de `tracing`. |
| `JWT_SECRET` | Sí (≥32 chars) | — | Secreto HMAC para firmar los JWT. |
| `JWT_EXPIRACION_MINUTOS` | No | `60` | Validez del JWT y `Max-Age` de las cookies (1–43200). |
| `COOKIE_SECURE` | No | `false` | Atributo `Secure` de las cookies. En producción con HTTPS debe ser `true`. |
| `COOKIE_SAMESITE` | No | `lax` | `lax`, `strict` o `none` (`none` exige `COOKIE_SECURE=true`). |
| `COOKIE_SESION_NOMBRE` | No | `sesion` | Nombre de la cookie HttpOnly que lleva el JWT. |
| `COOKIE_CSRF_NOMBRE` | No | `csrf_token` | Nombre de la cookie HttpOnly del token CSRF. |
| `RATE_LIMIT_GLOBAL_POR_SEGUNDO` | No | `5` | Recarga de tokens por segundo (global). |
| `RATE_LIMIT_GLOBAL_BURST` | No | `30` | Ráfaga máxima (global). |
| `RATE_LIMIT_AUTH_POR_SEGUNDO` | No | `1` | Recarga de tokens por segundo en login/registro. |
| `RATE_LIMIT_AUTH_BURST` | No | `5` | Ráfaga máxima en login/registro. |

Los nombres de cookie solo admiten letras, números, `-` y `_` (máx. 64
caracteres) y deben ser distintos entre sí.

## Endpoints

| Método | Ruta | Sesión | CSRF | Descripción |
|---|---|---|---|---|
| GET | `/health` | No | No | Estado del servidor y de la BD. |
| POST | `/auth/registro` | No | Sí | Crea usuario y abre sesión. Body: `{nombre, email, password}` → 201 `{usuario, expira_en, csrf_token}` + cookies. |
| POST | `/auth/login` | No | Sí | Body: `{email, password}` → 200 `{usuario, expira_en, csrf_token}` + cookies. |
| POST | `/auth/logout` | No | Sí | Borra las cookies de sesión y CSRF → 204. |
| GET | `/auth/csrf` | No | No | Devuelve `{csrf_token}`; emite cookie CSRF si no existe. |
| GET | `/auth/perfil` | Cookie JWT | No | Datos del usuario autenticado. |
| GET | `/notas?limite=20&offset=0` | Cookie JWT | No | Lista paginada de notas. |
| POST | `/notas` | Cookie JWT | Sí | Crea nota. Body: `{titulo, contenido?}` → 201. |
| GET | `/notas/{id}` | Cookie JWT | No | Obtiene una nota. |
| PATCH | `/notas/{id}` | Cookie JWT | Sí | Actualiza campos enviados (`titulo`, `contenido`, `archivada`). |
| DELETE | `/notas/{id}` | Cookie JWT | Sí | Borra nota → 204. |
| GET | `/productos?limite=20&offset=0` | Cookie JWT | No | Lista paginada de productos. |
| POST | `/productos` | Cookie JWT | Sí | Body: `{nombre, sku, precio_centavos?, stock?}` → 201. |
| GET | `/productos/{id}` | Cookie JWT | No | Obtiene un producto. |
| PATCH | `/productos/{id}` | Cookie JWT | Sí | Actualiza campos enviados. |
| DELETE | `/productos/{id}` | Cookie JWT | Sí | Borra producto → 204. |

Notas de la API:
- **JWT solo en cookie**: el token ya no se devuelve en el cuerpo ni se acepta
  la cabecera `Authorization`.
- **CSRF obligatorio en métodos mutantes**: `POST`, `PATCH` y `DELETE` (incluidos
  login, registro y logout) requieren que la cabecera `X-CSRF-Token` coincida
  con la cookie `csrf_token`. Si el cliente envía `Origin`, debe pertenecer a
  `ALLOWED_ORIGIN`.
- `limite`: 1–100 (por defecto 20). `offset`: 0–1 000 000 (por defecto 0).
- Los DTOs usan `#[serde(deny_unknown_fields)]`: un campo desconocido devuelve 422.
- `sku` se normaliza a MAYÚSCULAS y solo admite letras ASCII, números, `-` y `_`.
- `precio_centavos` y `stock` deben ser ≥ 0 (se rechaza con 422 si son negativos).
- Los recursos son **compartidos entre todos los usuarios autenticados** (no hay
  propietario por usuario).

## Autenticación con cookies y CSRF

1. El navegador pide `GET /auth/csrf`. El servidor responde
   `{"csrf_token":"..."}` y fija la cookie `csrf_token` (`HttpOnly`).
2. Para `POST /auth/login` o `POST /auth/registro` se envía la cabecera
   `X-CSRF-Token` con ese valor. Si las credenciales son correctas, el servidor:
   - fija la cookie `sesion` con el JWT (`HttpOnly`, `Path=/`, `SameSite=Lax`,
     `Max-Age` = expiración del JWT, sin `Domain`);
   - **rota** el token CSRF y fija la nueva cookie `csrf_token`;
   - devuelve `{usuario, expira_en, csrf_token}`. El frontend debe guardar el
     `csrf_token` nuevo en memoria y usarlo en las siguientes mutaciones.
3. En cada petición protegida el navegador envía automáticamente la cookie
   `sesion`; el middleware `exigir_token` lee el JWT de ahí y valida firma,
   expiración y emisor.
4. En cada mutación (`POST`, `PATCH`, `DELETE`) el frontend envía
   `X-CSRF-Token` con el último token recibido. El middleware `csrf::exigir_csrf`
   compara cookie y cabecera en tiempo constante y valida `Origin` si existe.
5. `POST /auth/logout` borra ambas cookies (`Max-Age=0`) y responde 204. Es
   pública para poder cerrar sesión con un JWT caducado, pero exige CSRF.

Si el token CSRF caduca o se rota en otra pestaña, la API responde
`403 CSRF_INVALIDO`. El cliente puede pedir de nuevo `GET /auth/csrf` y repetir
la petición una vez.

En desarrollo, Vite hace proxy de `/api` hacia `http://127.0.0.1:3001`, de modo
que frontend y API son mismo origen y las cookies funcionan sin CORS. En
producción se recomienda servir SPA y API bajo el mismo dominio con HTTPS y
`COOKIE_SECURE=true`. Si se usa otro dominio, configura `ALLOWED_ORIGIN` con el
origen exacto del frontend y `COOKIE_SAMESITE=none` + `COOKIE_SECURE=true`.

## Ejemplos con curl

`curl` necesita guardar y reenviar cookies con `-c`/`-b` y enviar el token CSRF
en las mutaciones. Los ejemplos usan `jq` para extraer el token:

```bash
BASE=http://127.0.0.1:3001
JAR=/tmp/backend-cookies.txt

# 1. Token CSRF inicial (crea la cookie csrf_token)
CSRF=$(curl -s -c "$JAR" "$BASE/auth/csrf" | jq -r .csrf_token)

# 2. Registro: abre sesión, rota el CSRF y devuelve usuario + expira_en + csrf_token
RESPUESTA=$(curl -s -b "$JAR" -c "$JAR" -X POST "$BASE/auth/registro" \
  -H 'Content-Type: application/json' \
  -H "X-CSRF-Token: $CSRF" \
  -d '{"nombre":"Ana","email":"ana@ejemplo.com","password":"secreta123"}')
echo "$RESPUESTA" | jq
CSRF=$(echo "$RESPUESTA" | jq -r .csrf_token)

# 3. Perfil (la cookie sesion viaja sola con -b)
curl -s -b "$JAR" "$BASE/auth/perfil" | jq

# 4. Crear nota
curl -s -b "$JAR" -X POST "$BASE/notas" \
  -H 'Content-Type: application/json' \
  -H "X-CSRF-Token: $CSRF" \
  -d '{"titulo":"Primera nota","contenido":"Hola Rust"}' | jq

# 5. Listar notas paginadas
curl -s -b "$JAR" "$BASE/notas?limite=10&offset=0" | jq

# 6. Actualizar parcialmente (solo los campos que cambian)
curl -s -b "$JAR" -X PATCH "$BASE/notas/1" \
  -H 'Content-Type: application/json' \
  -H "X-CSRF-Token: $CSRF" \
  -d '{"archivada":true}' | jq

# 7. Crear producto
curl -s -b "$JAR" -X POST "$BASE/productos" \
  -H 'Content-Type: application/json' \
  -H "X-CSRF-Token: $CSRF" \
  -d '{"nombre":"Teclado","sku":"tec-001","precio_centavos":4999,"stock":10}' | jq

# 8. Borrar producto
curl -s -o /dev/null -w '%{http_code}\n' -b "$JAR" -X DELETE \
  "$BASE/productos/1" -H "X-CSRF-Token: $CSRF"

# 9. Sin CSRF -> 403 JSON
curl -s -b "$JAR" -X POST "$BASE/notas" \
  -H 'Content-Type: application/json' \
  -d '{"titulo":"No permitida"}'
# {"codigo":"CSRF_INVALIDO","mensaje":"Falta el token CSRF o no coincide con la cookie"}

# 10. Logout: borra las cookies de sesión y CSRF
curl -s -o /dev/null -w '%{http_code}\n' -b "$JAR" -c "$JAR" \
  -X POST "$BASE/auth/logout" -H "X-CSRF-Token: $CSRF"

# 11. Sin sesión -> 401 JSON
curl -s -b "$JAR" "$BASE/auth/perfil"
# {"codigo":"NO_AUTORIZADO","mensaje":"No hay una sesión activa"}
```

> Login/registro comparten el rate limit estricto (1/s, ráfaga 5). Si repites
> muchas peticiones seguidas recibirás `429` con `Retry-After`.

## Formato de errores

Todos los errores (incluidos JSON inválido, ruta inexistente, CSRF, rate limit,
etc.) tienen esta forma:

```json
{
  "codigo": "VALIDACION",
  "mensaje": "no puede superar 160 caracteres",
  "campo": "titulo"
}
```

`campo` solo aparece en errores de validación. Códigos HTTP usados:

| HTTP | `codigo` | Cuándo |
|---|---|---|
| 400 | `PETICION_INVALIDA` | JSON mal formado, id no numérico, query inválida. |
| 401 | `NO_AUTORIZADO` | Sin cookie de sesión, JWT inválido/expirado, credenciales incorrectas. |
| 403 | `CSRF_INVALIDO` | Falta el token CSRF, no coincide con la cookie o `Origin` no permitido. |
| 404 | `NO_ENCONTRADO` | Recurso o ruta inexistente. |
| 405 | `METODO_NO_PERMITIDO` | Método HTTP no soportado en esa ruta. |
| 408 | — | Timeout de 10 s (lo genera `tower-http`). |
| 409 | `CONFLICTO` | Email o SKU duplicado. |
| 413 | `CUERPO_DEMASIADO_GRANDE` | Body > 64 KB. |
| 415 | `TIPO_NO_SOPORTADO` | Falta `Content-Type: application/json`. |
| 422 | `VALIDACION` | Campo inválido o ausente. |
| 429 | `DEMASIADAS_PETICIONES` | Rate limit superado (incluye `Retry-After`). |
| 500 | `ERROR_INTERNO` | Error inesperado; el detalle solo va a los logs. |

## Seguridad aplicada

- **Contraseñas**: Argon2id con salt aleatorio; nunca se devuelve el hash.
- **JWT HS256 en cookie HttpOnly**: el token nunca se serializa en el cuerpo de
  la respuesta ni es accesible desde JavaScript. Se verifica firma, expiración,
  `iss` y algoritmo fijado (evita confusión de algoritmos) y `sub` numérico.
- **Cookies seguras**: `HttpOnly`, `Path=/`, `SameSite` configurable (`Lax` por
  defecto), `Secure` configurable, *host-only* (sin `Domain`) y `Max-Age` igual
  a la expiración del JWT. `SameSite=None` exige `Secure=true`.
- **Protección CSRF (double-submit cookie)**: token aleatorio de 32 bytes
  (64 hex) en cookie `HttpOnly`; las mutaciones exigen que `X-CSRF-Token`
  coincida con la cookie (comparación en tiempo constante) y que `Origin`, si
  existe, esté en `ALLOWED_ORIGIN`. El token CSRF se rota en login/registro.
- **Login sin enumeración**: mismo 401 exista o no el email; se verifica contra
  un hash señuelo para igualar tiempos.
- **Logout protegido por CSRF**: es público para poder limpiar cookies caducadas,
  pero no puede ser disparado por un sitio de terceros.
- **Rutas protegidas por grupo**: `.route_layer(exigir_token)` sobre todo el
  router privado, para que ninguna ruta nueva quede sin auth por descuido.
- **Rate limiting por IP**: global (5/s, burst 30) y estricto en login/registro
  (1/s, burst 5). Respuesta 429 en JSON con `Retry-After`.
- **Body limit** 64 KB, **timeout** 10 s, **CatchPanicLayer**.
- **Cabeceras**: `X-Content-Type-Options`, `X-Frame-Options`, `Referrer-Policy`,
  `Content-Security-Policy`, `Cache-Control: no-store`, `Permissions-Policy`.
- **CORS** restringido a `ALLOWED_ORIGIN` (nunca `*`), con
  `allow_credentials(true)` para enviar cookies y solo las cabeceras
  `Content-Type` y `X-CSRF-Token`.
- **SQL injection**: todas las consultas usan binds `$1`, `$2`...
- **Validación centralizada** de longitudes, rangos, SKU, email y contraseña.
- **Errores internos opacos** para el cliente; detalle solo en logs `tracing`.
- **Consultas migradas automáticamente** con checksum de sqlx.
- **Apagado ordenado** con SIGINT/SIGTERM.

Fuera de alcance (ideas para ampliar): HTTPS/HSTS en el proxy inverso,
propiedad de recursos por usuario, refresh tokens, revocación de sesiones,
roles/permisos, bloqueo de cuenta tras intentos fallidos, verificación de email.

## Migraciones

Los archivos viven en `backend/migrations/` con nombres `NNNN_descripcion.sql`.
`AppState::connect` ejecuta `sqlx::migrate!("./migrations")` al arrancar y sqlx
registra las aplicadas en la tabla `_sqlx_migrations` (no se re-ejecutan).

Para añadir una migración: crea `migrations/0003_mi_cambio.sql`. Se aplicará la
próxima vez que arranques el servidor.

## Añadir un endpoint nuevo

1. **Modelo** (si hace falta): crea `src/models/algo.rs` y declara
   `pub mod algo;` en `src/models/mod.rs`.
2. **Handler**: crea `src/handlers/algo.rs` con funciones `async` que devuelvan
   `Result<Json<T>, ApiError>` y declara `pub mod algo;` en
   `src/handlers/mod.rs`.
3. **Rutas**: crea `src/routes/algo.rs` con `pub fn router() -> Router<AppState>`
   y declara `pub mod algo;` en `src/routes/mod.rs`.
4. **Montaje**:
   - Público: `.merge(algo::router())` en el router público de
     `src/routes/mod.rs`.
   - Protegido por JWT: `.merge(algo::router())` dentro de `protegidas`.
   - Las mutaciones nuevas quedan cubiertas automáticamente por el middleware
     CSRF global.
5. **Validación**: añade funciones en `src/validation.rs` si hay reglas nuevas.

## Pruebas y calidad

```bash
cargo fmt --check
cargo check
cargo clippy --all-targets -- -D warnings
cargo test
```

Los tests unitarios cubren validaciones, paginación, configuración (incluida la
política `SameSite`), tokens CSRF y autenticación (hash Argon2, JWT válido,
firma incorrecta y token expirado). No necesitan PostgreSQL.

## Notas para el frontend

- Enviar cookies en todas las peticiones (`withCredentials: true` en Axios o
  proxy same-origin en desarrollo). No se usa `Authorization`.
- Antes de la primera mutación, obtener `GET /auth/csrf` y guardar el token
  **solo en memoria**; tras login/registro usar el `csrf_token` nuevo de la
  respuesta (rota el anterior).
- Enviar `X-CSRF-Token` en todo `POST`, `PATCH` y `DELETE`.
- Si una mutación responde `403 CSRF_INVALIDO`, pedir `GET /auth/csrf` y
  reintentar una vez.
- Un `401` en `/auth/perfil` significa "no hay sesión" (redirigir a login); un
  `401` en `/notas` o `/productos` también indica sesión inválida/expirada. Un
  error de red o `5xx` no debe tratarse como logout.
- Los errores tienen forma `{codigo, mensaje, campo?}`; `campo` permite asociar
  el 422 o el 409 al input correspondiente.
- Los listados aceptan `?limite=&offset=` y devuelven un array JSON sin total
  (por defecto 20 elementos); usar `limite` fijo y `offset` para paginar.
- El `sku` se guarda en mayúsculas; el PATCH parcial debe enviar solo los
  campos modificados (`deny_unknown_fields`).
- Los recursos son compartidos entre todos los usuarios autenticados y
  `/auth/perfil` es de solo lectura.
