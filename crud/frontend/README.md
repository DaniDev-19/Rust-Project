# Frontend · Gestor de Notas y Productos

SPA en **React 19 + TypeScript + Vite** para consumir la API en Rust de
`../backend/`. Interfaz clara y accesible, con autenticación mediante cookies
`HttpOnly` y protección CSRF.

## Requisitos

- Node.js 20+ (probado con Node 24).
- Backend en marcha en `http://127.0.0.1:3001` (ver `../backend/README.md`).
- PostgreSQL con la base de datos del backend disponible.

## Puesta en marcha

```bash
cd crud/frontend
npm install
# Opcional: copia la plantilla de entorno
cp .env.example .env
npm run dev
```

Abre `http://localhost:5173`.

En desarrollo Vite hace proxy de `/api/*` hacia `http://127.0.0.1:3001/*`, de
modo que frontend y API son mismo origen y las cookies `HttpOnly` funcionan sin
CORS. El backend debe permitir el origen `http://localhost:5173` en
`ALLOWED_ORIGIN` (es el valor por defecto).

### Scripts

| Comando | Descripción |
|---|---|
| `npm run dev` | Servidor de desarrollo con HMR y proxy `/api`. |
| `npm run build` | Comprueba tipos (`tsc -b`) y genera el bundle de producción en `dist/`. |
| `npm run lint` | Ejecuta ESLint sobre todo el proyecto. |
| `npm run preview` | Sirve localmente el bundle de `dist/`. |

## Stack

- **React 19** + **TypeScript** estricto (`verbatimModuleSyntax`,
  `erasableSyntaxOnly`, sin variables sin usar).
- **Vite 7** con alias `@` → `src` y React Compiler.
- **React Router 8** (`createBrowserRouter`) con páginas lazy, guardas de sesión
  y `errorElement` por ruta.
- **TanStack Query 5** para estado del servidor, caché e invalidaciones.
- **Axios** con un cliente único (`withCredentials`, interceptores de CSRF y
  normalización de errores).
- **React Hook Form + Zod 4** para formularios y validación tipada espejo del
  backend.
- **Tailwind CSS 4** con tema claro y componentes propios accesibles.
- **Zustand** solo para estado visual (menú móvil); nunca guarda tokens.
- **Sonner** para toasts y **lucide-react** para iconografía.

## Estructura

```text
src/
├── components/
│   ├── auth/        # LoginForm, RegistroForm
│   ├── errores/     # PaginaError, EstadoError, RouteErrorPage, ErrorBoundary
│   ├── layout/      # AppLayout (sidebar + topbar), AuthLayout, Marca
│   ├── notas/       # NotaFormModal
│   ├── productos/   # ProductoFormModal
│   └── ui/          # Button, Input, Field, Modal, ConfirmDialog, Pagination...
├── hooks/           # useAuth, useNotas, useProductos, useSalud, usePaginacionUrl
├── page/            # auth/{Login,Registro}, notas, productos, perfil
├── providers/       # QueryClient y AppProviders
├── router/          # createBrowserRouter, guardas, RootLayout
├── schemas/         # Validaciones Zod (comunes, auth, nota, producto, paginación)
├── services/        # http (Axios + CSRF), auth, notas, productos, salud
├── store/           # ui.store (solo estado visual)
├── types/           # DTOs tipados de la API
└── utils/           # constantes, formato, errores, cn, navegación
```

## Rutas

| Ruta | Acceso | Descripción |
|---|---|---|
| `/login` | Solo invitados | Inicio de sesión. Si ya hay sesión redirige a `/notas`. |
| `/registro` | Solo invitados | Crear cuenta (auto-login). |
| `/` | Protegida | Redirige a `/notas`. |
| `/notas` | Protegida | Listado paginado, crear, editar, archivar y eliminar notas. |
| `/productos` | Protegida | Listado paginado, crear, editar, activar/desactivar y eliminar productos. |
| `/perfil` | Protegida | Datos de la cuenta e información de seguridad de la sesión. |
| `*` | Pública | Pantalla 404. |

Las rutas protegidas se envuelven en `RequireAuth`: mientras se comprueba la
sesión se muestra un loader; un error de red o `5xx` muestra pantalla de error
con reintento; solo un `401` (sin sesión) redirige a `/login` recordando la ruta
de origen. `GuestOnly` hace lo contrario en login/registro.

## Autenticación con cookies y CSRF

- El JWT vive en la cookie `HttpOnly` `sesion`; JavaScript no puede leerla.
- El token CSRF también está en una cookie `HttpOnly` (`csrf_token`) y se
  obtiene por JSON (`GET /auth/csrf` o la respuesta de login/registro). Se
  guarda **solo en memoria** (`services/http.ts`), nunca en `localStorage` ni
  `sessionStorage`.
- Antes de cada `POST`, `PATCH` o `DELETE`, el interceptor añade
  `X-CSRF-Token`. Si falta el token, lo pide una sola vez (single-flight) para
  no disparar peticiones duplicadas.
- Si una mutación responde `403 CSRF_INVALIDO`, el interceptor limpia el token,
  pide uno nuevo y reintenta la petición una vez.
- Si una ruta protegida responde `401`, `RootLayout` limpia la caché, marca la
  sesión como anónima y redirige a `/login?motivo=sesion-expirada`.
- La sesión se modela como una query de TanStack Query (`["auth", "perfil"]`);
  un `401` en `/auth/perfil` se traduce en `null` (anónimo), no en un error.

## Manejo de errores

- Todos los fallos de Axios/red se normalizan a `ApiError` en
  `services/http.ts` y se traducen a configuración visual en `utils/errores.ts`.
- `components/errores/PaginaError.tsx` cubre pantallas dedicadas para **400,
  401, 403, 404, 408, 409, 413, 415, 422, 429, 500, 503** y errores de conexión,
  con icono, título, descripción, código y acciones de reintentar/volver/inicio.
- `EstadoError` es la variante compacta para errores dentro de una página
  (listados, perfil, etc.).
- `RouteErrorPage` conecta los `errorElement` de React Router con ese catálogo;
  `ErrorBoundary` es la red de seguridad global ante errores de render.
- Los `422` con `campo` y los `409` (email/SKU duplicado) se asocian al input
  correspondiente en los formularios; los `429` muestran `Retry-After` cuando
  está disponible.
- Un `offset` inválido en la URL (`/notas?offset=abc`) lanza un error 400 y se
  muestra la pantalla dedicada dentro del layout.

## Paginación y datos

- El backend devuelve arrays JSON sin total. El frontend usa `limite=10` fijo y
  `offset` sincronizado con la URL (`?offset=20`), validado con Zod.
- “Siguiente” se habilita solo si la página devolvió exactamente `limite`
  elementos; “Anterior” se deshabilita en `offset=0`.
- Las mutaciones invalidan las listas correspondientes y los `PATCH` envían solo
  los campos que cambiaron.
- La caché global usa `staleTime` de 30 s (5 min para sesión, 60 s para salud),
  sin reintentos en `4xx` y como máximo uno en red/`5xx`, para respetar el rate
  limit del backend.

## Configuración y personalización

- `VITE_API_URL` (`.env.example`): por defecto `/api`. En producción se
  recomienda servir SPA y API bajo el mismo dominio con HTTPS; si usas otro
  dominio, configura CORS y cookies (`SameSite=None`, `Secure=true`) en backend.
- `src/utils/constantes.ts`: límites de validación espejo del backend, tamaño de
  página y formato de moneda (`FORMATO_MONEDA.locale` / `currency`).
- `src/utils/format.ts`: conversión exacta de precio texto ↔ centavos sin coma
  flotante y formateo de fechas en español.
- `src/utils/errores.ts`: catálogo central de textos y variantes por status.

## Verificación

```bash
npm run lint
npm run build
```

El flujo completo se verificó contra el backend real con Chrome headless:
registro con auto-login, cookies `HttpOnly`/`SameSite=Lax`, refresco y reintento
de CSRF, CRUD de notas y productos, paginación/validación, perfil, pantallas
400/404, logout, protección de rutas y login posterior.
