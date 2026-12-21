# self-hosting-media

Biblioteca multimedia autoalojada para ver series, películas, videos y shorts desde el teléfono. El catálogo en el backend se alimenta escaneando una carpeta de colecciones configurada en `SCAN_ROOT` (obligatoria): cada subdirectorio se convierte en un contenedor y sus videos se agregan automáticamente.

El backend refleja el catálogo en SQLite, sirve los videos con soporte de `Range` (seek) y entrega thumbnails/banners con caché en disco. La app Expo muestra la biblioteca en grilla, el detalle con reproductor, «Continuar viendo» y un feed vertical de shorts.

Sin usuarios ni autenticación: está pensado para una red de confianza (LAN o Tailscale). **No exponer el servicio fuera de la LAN**: cualquiera con acceso a la URL puede ver el catálogo, disparar importaciones y editar el estado de reproducción. Los archivos de medios se montan **solo lectura**; la aplicación nunca los modifica ni los borra.

## Arquitectura

- **Backend** (`backend/`): Rust (edición 2024) + Axum con SQLite vía `sqlx` y migraciones embebidas en `backend/migrations/`. Importa escaneando `SCAN_ROOT` mediante `POST /api/import`, al arrancar (`IMPORT_ON_STARTUP=true`) y por watcher con debounce (`WATCH_LIBRARY=true`). Las importaciones exitosas se notifican por SSE en `GET /api/events` y el frontend invalida sus queries. Genera thumbnails (320 px por defecto, configurable con `w=64..1024`) y banners 1280×720 con `ffmpeg`, con sidecars (`poster.*`/`banner.*`/etc.), fallback de episodios en contenedores y caché con ETag/304. Se puede editar `description` y agregar tags manuales con `PATCH /api/media/{id}` (o `/api/library/{id}`); el resto de los metadatos sigue siendo de solo lectura desde la API.
- **Frontend** (`frontend/`): Expo SDK 58 + Expo Router + NativeWind (Tailwind) + TanStack Query + `expo-video`/`expo-image`. Habla con el backend por HTTP/SSE; la URL inicial se configura con `EXPO_PUBLIC_API_URL` (fallback `http://192.168.1.71:8081`) y se puede cambiar desde Ajustes.
- **Despliegue**: `docker-compose.yml` en la raíz construye `backend/Dockerfile` (multi-stage; la imagen final incluye `ffmpeg`/`ffprobe`). El compose publica `${API_PORT:-8081}` en el host hacia el puerto `8080` del contenedor.

Diseño y reglas completas en [`docs/plan.md`](./docs/plan.md) y contrato HTTP en [`docs/api.md`](./docs/api.md).

## Requisitos

- **Servidor**: Docker + Docker Compose. La imagen ya incluye `ffmpeg` y `ffprobe`.
- **Desarrollo frontend**: Node.js 22+ y npm (hay `package-lock.json`; no usar bun).
- **Desarrollo backend**: Rust/cargo (edición 2024) y `ffmpeg`/`ffprobe` en el host para thumbnails y `ffprobe`.

## Despliegue en el servidor (192.168.1.71)

1. Copiar la plantilla de entorno y ajustarla:

   ```bash
   cp .env.example .env
   ```

   - `MEDIA_ROOT`: ruta del **host** con los medios. El compose la monta solo lectura en `/srv/data` dentro del contenedor. Si se deja el default `/srv/data`, host y contenedor comparten la misma ruta.
   - `SCAN_ROOT`: carpeta de colecciones tal como se ve **dentro del contenedor** (por defecto `/srv/data/folders`), no la ruta del host. Es obligatoria y no puede estar vacía.
   - `API_PORT`: puerto publicado en el host (default `8081`).
   - `./data` (junto al `docker-compose.yml`) se monta en `/data` y guarda SQLite (`library.db`) y la caché de thumbnails (`thumbnails/`).

2. Colocar las colecciones con videos dentro de `$MEDIA_ROOT/folders` o en la carpeta de `SCAN_ROOT` dentro del montaje. Cada subdirectorio se vuelve un contenedor y sus videos se agregan automáticamente; los archivos sueltos en la raíz de `SCAN_ROOT` no se listan. Ver las reglas de ingesta en [`docs/api.md`](./docs/api.md) y [`docs/plan.md`](./docs/plan.md).

3. Levantar (o reconstruir si se viene de un esquema anterior incompatible):

   ```bash
   docker compose up -d --build
   ```

   Si se viene de una base vieja incompatible, antes de arrancar:

   ```bash
   docker compose down
   rm -f data/library.db data/library.db-wal data/library.db-shm
   rm -rf data/thumbnails
   docker compose up -d --build
   ```

4. Verificar salud, importación y estado:

   ```bash
   curl -fsS http://192.168.1.71:8081/api/health
   curl -fsS -X POST http://192.168.1.71:8081/api/import
   curl -fsS http://192.168.1.71:8081/api/import/status
   curl -N http://192.168.1.71:8081/api/events
   ```

   Con `IMPORT_ON_STARTUP=true` (default) se importa automáticamente al arrancar. Si `SCAN_ROOT` no existe o no es un directorio, el backend arranca degradado y el error queda en `lastError` de `/api/import/status`. Con `WATCH_LIBRARY=true` el backend reimporta al cambiar `SCAN_ROOT` y emite `import-finished` por `/api/events`; el frontend invalida sus datos automáticamente.

### Variables principales

El compose pasa al contenedor las variables de `.env` con los mismos defaults que el backend (`backend/.env.example` documenta cada una):

| Variable | Default | Uso |
| --- | --- | --- |
| `API_PORT` | `8081` | Puerto del host publicado al 8080 del contenedor (solo compose). |
| `MEDIA_ROOT` | `/srv/data` | Ruta del host montada en `/srv/data` solo lectura (solo compose). |
| `SCAN_ROOT` | `/srv/data/folders` en compose | Obligatoria; carpeta de colecciones a escanear dentro del contenedor. |
| `DATABASE_URL` | `sqlite:///data/library.db?mode=rwc` | SQLite. |
| `THUMB_CACHE_DIR` | `/data/thumbnails` | Caché de thumbnails/banners generados. |
| `IMPORT_ON_STARTUP` | `true` | Importar al arrancar si `SCAN_ROOT` está disponible. |
| `WATCH_LIBRARY` | `true` | Watcher con debounce y emisión SSE. |
| `CLEAR_THUMB_CACHE_ON_IMPORT` | `true` | Limpiar caché de thumbnails tras importación exitosa. |
| `THUMB_WIDTH` / `THUMB_CACHE_MB` / `THUMB_CONCURRENCY` / `THUMB_TIMEOUT_SECS` | `320` / `512` / `2` / `15` | Ajustes de thumbnails y `ffmpeg`. |
| `RUST_LOG` | `info` | Nivel de logs del backend. |

Para cambiar título, jerarquía, artwork o tags de escaneo se modifica la estructura de carpetas o los sidecars y se reimporta; quitar un item de la fuente elimina su fila de SQLite sin tocar archivos. La descripción y las tags manuales se pueden editar con `PATCH /api/media/{id}` o `PATCH /api/library/{id}` y sobreviven a las reimportaciones. El volumen de medios siempre se monta read-only.

## Frontend

La URL inicial del backend se define en `frontend/.env` (`EXPO_PUBLIC_API_URL=http://192.168.1.71:8081`) o al iniciar; si no está definida, la app usa `http://192.168.1.71:8081`. También se puede cambiar en **Ajustes** (se valida la URL, se guarda en el dispositivo y se restaura la predeterminada cuando se desea):

```bash
cd frontend
npm install
EXPO_PUBLIC_API_URL=http://192.168.1.71:8081 npm start
```

Comandos desde `frontend/`:

```bash
npm start          # servidor de desarrollo (QR para Expo Go)
npm run android    # abrir en Android
npm run ios        # abrir en iOS
npm run web        # abrir en el navegador
npm run tunnel     # túnel ngrok
npm run lint       # expo lint
npm test           # Jest con jest-expo (tests unitarios en __tests__/)
npx tsc --noEmit   # verificar tipos
```

El backend debe ser accesible desde el teléfono (misma LAN/Wi-Fi o Tailscale). En la app: **Inicio** muestra videos y «Continuar viendo», **Biblioteca** permite buscar y filtrar por tag, **Detalle** reproduce con reanudación y acciones de visto/favorito/abandonado, **Shorts** muestra el feed vertical paginado con orden aleatorio estable opcional, y **Ajustes** permite cambiar la URL del servidor, muestra su estado, preferencias de shorts y un árbol de contenedores para ocultar o mostrar cada contenedor y todo su subárbol en la app (preferencia en memoria).

## Desarrollo backend local (sin Docker)

Desde `backend/`, con `ffmpeg`/`ffprobe` instalados:

```bash
DATABASE_URL="sqlite:///tmp/opencode/library.db?mode=rwc" \
THUMB_CACHE_DIR="/tmp/opencode/thumbnails" \
SCAN_ROOT="/ruta/a/colecciones" \
BIND_ADDR="127.0.0.1:8080" \
cargo run
```

Luego importar con `curl -X POST http://127.0.0.1:8080/api/import`. Para una base local nueva borrar cualquier `library.db` existente.

Verificación:

```bash
cd backend
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test

cd ../frontend
npm test
npx tsc --noEmit
npm run lint
```

## Estructura del repo

```
backend/            API Rust/Axum + SQLite (Dockerfile, .dockerignore, migraciones, módulos, tests)
frontend/           App Expo SDK 58 (rutas en src/app, componentes, hooks, tests en __tests__/)
docs/               plan.md (diseño), api.md (contrato HTTP), refactor-plan.md, archive/ (histórico)
docker-compose.yml  Despliegue del backend en el servidor
.env.example        Plantilla de entorno para Docker Compose
```
