# ClipVault Local

Aplicación de escritorio para guardar, buscar, fijar, duplicar y copiar snippets locales. Construida con Tauri v2, Rust, React 19, TypeScript, Tailwind CSS 4 y SQLite.

Los datos se guardan en una base SQLite dentro de `app_data_dir`, sin servidor HTTP ni base de datos externa.

## Funcionalidades

- CRUD completo de snippets.
- Búsqueda por título, contenido y etiqueta.
- Fijado de snippets frecuentes.
- Copiado al portapapeles mediante un comando Rust.
- Bandeja del sistema con acceso rápido a elementos fijados.
- Notificación nativa después de copiar.
- Comprobación e instalación firmada de actualizaciones desde la interfaz (AppImage Linux).
- Persistencia SQLite local con transacciones, journal WAL e índice para los snippets.
- Migración automática de una sola vez desde el antiguo archivo JSON, conservándolo como respaldo.
- Empaquetado nativo mediante Tauri.

## Stack

**Frontend:** React, TypeScript, Vite y Tailwind CSS 4.

**Backend:** Tauri v2 y Rust.

**Actualizaciones:** `tauri-plugin-updater` valida artefactos con minisign; `tauri-plugin-process` reinicia la aplicación después de instalar.

El icono de marca está dibujado en `public/clipvault.svg`. Se usa como favicon de la interfaz y es la fuente para generar los PNG, ICO e ICNS que Tauri integra en la ventana, la bandeja y los instaladores.

**Crates principales:** `serde`, `serde_json`, `rusqlite` con SQLite integrado, `uuid`, `arboard` y `tauri-plugin-notification`.

## Arquitectura

```text
src/
├── api/
│   └── snippets.ts       # Llamadas invoke al backend
├── components/
│   ├── Modal.tsx
│   ├── SnippetCard.tsx
│   └── SnippetEditor.tsx
├── hooks/
│   ├── useSnippets.ts    # Estado React y operaciones
│   └── useUpdater.ts    # Comprobación, descarga e instalación segura
├── types/
│   └── snippet.ts
└── App.tsx

src-tauri/src/
├── commands.rs           # Frontera IPC
├── lib.rs                # Plugins, estado y arranque
├── main.rs               # Entrada nativa
├── models.rs             # Modelo y validación
├── state.rs              # Conexión SQLite compartida con Mutex
├── storage.rs            # SQLite y migración inicial desde JSON
├── tray.rs               # Bandeja del sistema
└── updater.rs            # Detecta si corre como AppImage

src-tauri/capabilities/
└── default.json
```

Cada responsabilidad está separada: React no accede directamente al sistema de archivos y Rust no contiene componentes visuales.

## Flujo de datos

Ejemplo al crear un snippet:

1. `SnippetEditor` valida y construye un `SnippetInput`.
2. `useSnippets` llama al módulo `snippetsApi`.
3. `snippets.ts` ejecuta `invoke("create_snippet", { input })`.
4. Tauri deserializa el argumento Rust.
5. `SnippetInput::validate` aplica los límites.
6. `commands.rs` genera el UUID y coordina la operación con SQLite.
7. `storage.rs` persiste el snippet en SQLite.
8. `tray.rs` reconstruye el menú con los elementos fijados.
9. React recibe el resultado y actualiza la interfaz.

## Modelo

```typescript
type Snippet = {
  id: string;
  title: string;
  content: string;
  tag: string | null;
  pinned: boolean;
  createdAt: number;
};
```

El backend usa `i64` para `createdAt`. Serde convierte los nombres al formato camelCase usado por TypeScript.

## Persistencia y migración

La base se llama `clipvault.sqlite3` y se encuentra dentro de `app_data_dir` (en Linux, normalmente `~/.local/share/com.jp.clipvault-local/clipvault.sqlite3`). La tabla `snippets` guarda identificador, título, contenido, etiqueta, estado fijado y fecha de creación. SQLite garantiza escrituras atómicas; WAL permite lecturas y escrituras locales eficientes. La conexión se comparte entre comandos mediante un `Mutex`, ya que `rusqlite::Connection` requiere sincronización para su uso compartido.

Al primer inicio con esta versión:

1. ClipVault busca el archivo anterior `clipvault-snippets.json` en el mismo directorio de datos.
2. Si existe, valida el JSON e importa sus snippets dentro de una transacción SQLite.
3. Registra que la importación se completó y no vuelve a importar en los siguientes inicios.
4. Mantiene el JSON original intacto como respaldo; no lo borra.

Si el JSON antiguo está dañado, la aplicación informa el error y conserva el archivo sin cambios para evitar perder datos. Para volver a JSON no se debe borrar el archivo SQLite accidentalmente: exportar/migrar datos deberá hacerse de forma explícita.

## Seguridad y validación

- Título: obligatorio y máximo 100 caracteres.
- Contenido: obligatorio y máximo 50.000 caracteres.
- Etiqueta: opcional y máximo 30 caracteres.
- Espacios externos eliminados antes de guardar.
- Identificadores generados con UUID v4.
- La copia al portapapeles del sistema se ejecuta en Rust y devuelve errores al frontend.
- Conexión SQLite protegida por `Mutex`.
- La base de datos local no está cifrada; protege el equipo y la cuenta del sistema operativo como lo harías con cualquier archivo local sensible.
- CSP restringida para recursos locales.
- Permisos Tauri declarados explícitamente en `src-tauri/capabilities/default.json`.
- Sin servidor HTTP local ni rutas quemadas al sistema.

No agregues permisos Tauri que no sean necesarios para una funcionalidad concreta.

## Requisitos

- Node.js 20 o superior.
- npm.
- Rust estable y Cargo.
- Linux: GTK, WebKit y dependencias de Tauri.

Ubuntu/Debian:

```bash
sudo apt-get update
sudo apt-get install \
  libwebkit2gtk-4.1-dev \
  build-essential \
  curl \
  wget \
  file \
  libxdo-dev \
  libssl-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev
```

Windows: Visual Studio Build Tools con “Desktop development with C++”.

macOS: Xcode Command Line Tools mediante `xcode-select --install`.

## Instalación

Desde la raíz:

```bash
npm install
```

Cargo descargará las dependencias Rust durante la primera compilación.

## Desarrollo

```bash
npm run tauri dev
```

No abras `http://localhost:1420` directamente en Chrome como sustituto de la aplicación. Vite sirve el frontend, pero el portapapeles, el sistema de archivos y los comandos Rust solo existen dentro del WebView de Tauri.

El frontend usa Vite en `http://localhost:1420`. React tiene hot reload; Rust recompila al cambiar sus archivos.

Solo frontend:

```bash
npm run build
```

El resultado se genera en `dist/`.

## Comandos IPC

| Comando | Operación |
|---|---|
| `list_snippets` | Lee todos los snippets |
| `copy_snippet` | Copia al portapapeles y devuelve error si falla |
| `create_snippet` | Crea y persiste |
| `update_snippet` | Edita y persiste |
| `duplicate_snippet` | Crea una copia independiente |
| `toggle_pinned` | Activa o desactiva fijado |
| `delete_snippet` | Elimina y persiste |
| `is_appimage` | Informa si la aplicación corre desde un AppImage Linux |

Los resultados exitosos están tipados con Serde. Los errores se devuelven como `Result<T, String>`.

Al copiar, la tarjeta queda en estado “Copiado” brevemente. Si el portapapeles del sistema falla, la interfaz muestra el error en la tarjeta en lugar de indicar un éxito falso.

## Pruebas

Las pruebas de SQLite y de la migración JSON están en `src-tauri/src/storage.rs`.

```bash
cd src-tauri
cargo test
cargo fmt --check
cargo clippy -- -D warnings
```

Prueba manual:

1. Crear varios snippets.
2. Buscar por título, etiqueta y contenido.
3. Fijar y desfijar un elemento.
4. Copiarlo y comprobar el portapapeles.
5. Reiniciar y comprobar persistencia.
6. Usar la bandeja para copiar un elemento fijado.
7. Editar, duplicar y eliminar.

## Empaquetado

Las actualizaciones automáticas requieren firmar cada artefacto. La clave privada para la release `v0.2.0` se guarda localmente en `~/.tauri/clipvault-local-v2.key`, fuera del repositorio. No la subas a GitHub ni la compartas. Consérvala junto con su contraseña en un lugar seguro: sin esa clave no se podrán firmar futuras actualizaciones.

El botón de actualización funciona solo con la versión AppImage en Linux. Los paquetes `.deb` y `.rpm` se deben actualizar instalando el paquete nuevo manualmente. Debido a la rotación de clave de `v0.2.0`, las instalaciones anteriores deben actualizarse manualmente; las versiones posteriores firmadas con la clave actual podrán usar el botón.

Para compilar una release firmada en Linux x86_64:

```bash
TAURI_SIGNING_PRIVATE_KEY="$HOME/.tauri/clipvault-local-v2.key" npm run tauri build
```

Antes de cada release, incrementa la misma versión SemVer en `package.json`, `src-tauri/Cargo.toml` y `src-tauri/tauri.conf.json`. Después de compilar, crea el manifiesto firmado:

```bash
npm run release:manifest -- "Descripción breve de los cambios"
```

Adjunta a una release GitHub con tag `v<VERSION>`:

- `src-tauri/target/release/bundle/appimage/clipvault-local_<VERSION>_amd64.AppImage`
- El archivo `.AppImage.sig` generado junto al AppImage.
- `src-tauri/target/release/bundle/appimage/clipvault-update.json`

El manifiesto incluye la firma y URL del AppImage. La release debe ser la última release publicada del repositorio porque el endpoint configurado consulta `/releases/latest/`.

Para regenerar los iconos después de editar el SVG:

```bash
npx tauri icon public/clipvault.svg --output src-tauri/icons
```

Los artefactos quedan bajo `src-tauri/target/release/bundle/`.

- Linux: `.deb`, AppImage u otros formatos configurados por Tauri.
- Windows: MSI o EXE.
- macOS: DMG o app bundle.

Después de instalar:

1. Ejecutar la aplicación instalada, no `tauri dev`.
2. Crear snippets y reiniciar.
3. Verificar el portapapeles y las notificaciones.
4. Verificar la bandeja.
5. Comprobar que los datos persisten fuera del modo desarrollo.

## Solución de problemas

**Puerto 1420 ocupado:** detén el proceso anterior o modifica puerto y configuración HMR.

**Falta GLib/WebKit:** instala las dependencias Linux indicadas arriba.

**No aparece la bandeja:** en Linux depende del entorno gráfico e indicador de aplicaciones.

**Datos no encontrados:** busca `clipvault.sqlite3` en `app_data_dir`, no junto al ejecutable. Si actualizaste desde la versión JSON, el archivo `clipvault-snippets.json` debe estar en ese mismo directorio para que se importe.

**Permiso denegado:** revisa `src-tauri/capabilities/default.json` y agrega únicamente el permiso usado.

**El botón dice que no es compatible:** instala y ejecuta la variante AppImage; el botón no actualiza `.deb` ni `.rpm`.

**No se puede comprobar la release:** publica los tres artefactos firmados indicados arriba en la última release del repositorio.
