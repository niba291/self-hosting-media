# self-hosting-media

Biblioteca multimedia autoalojada para ver series, películas y shorts desde el teléfono. El catálogo se define en un JSON externo (`LIBRARY_JSON_PATH`, por defecto `data/library.json`), que el backend importa a SQLite como espejo absoluto; el backend sirve los videos con soporte de `Range` (seek) y thumbnails. La app muestra la biblioteca en grilla, el detalle con reproductor, «Continuar viendo» y un feed vertical de shorts.

Sin usuarios ni autenticación: está pensado para una red de confianza (LAN o Tailscale). **No exponer el servicio fuera de la LAN**: cualquiera con acceso a la URL puede ver el catálogo y disparar importaciones/editar el estado de reproducción.

## Arquitectura

- **Backend** (`backend/`): Rust + Axum con SQLite vía `sqlx` (migraciones embebidas en `backend/migrations/`). Importa el catálogo desde `data/library.json` (`POST /api/import`, también al arrancar si `IMPORT_ON_STARTUP=true`), sirve artwork explícito (`posterPath`/`bannerPath`) o fallback por sidecars/primer episodio y genera thumbnails/banners con `ffmpeg` (caché en disco con ETag/304). El tipo, título, jerarquía, tags y duración vienen del JSON; no hay inferencia por carpetas ni `PATCH`/`DELETE` de media. El volumen de medios se monta **read-only**: la app nunca escribe ni borra archivos de video; quitar un item del JSON y reimportar elimina solo su fila.
- **Frontend** (`frontend/`): Expo SDK 58 + Expo Router + NativeWind (Tailwind) + TanStack Query. Habla con el backend por HTTP; la URL se configura con `EXPO_PUBLIC_API_URL` (ver abajo).
- **Despliegue**: `docker-compose.yml` en la raíz levanta el backend con la imagen de `backend/Dockerfile` (multi-stage; la imagen final ya incluye `ffmpeg`/`ffprobe`).

Diseño completo en [`docs/plan.md`](./docs/plan.md) y contrato HTTP en [`docs/api.md`](./docs/api.md).

## Requisitos

- **Servidor**: Docker + Docker Compose. La imagen incluye `ffmpeg` y `ffprobe`; no hace falta instalarlos en el host.
- **Desarrollo frontend**: Node.js 22+ y npm (el proyecto usa npm; no hay `bun.lock`).
- **Desarrollo backend**: Rust/cargo (edición 2024) y `ffmpeg`/`ffprobe` en el host para thumbnails.

## Despliegue en el servidor (192.168.1.71)

1. Definir `MEDIA_ROOT` en `.env` con la ruta del host donde están los medios (p. ej. `/srv/data`): el compose la monta en el contenedor en la misma ruta, solo lectura. Las rutas relativas del JSON se resuelven bajo la carpeta de `library.json` (`data/` en el host, `/data` en el contenedor); las absolutas se usan tal cual. `SCAN_ROOT` indica la carpeta de colecciones dentro de ese montaje (p. ej. `/srv/data/folders`) y puede tener cualquier nombre; basta cambiarla en `.env`.

2. Colocar el catálogo en `data/library.json` (junto al `docker-compose.yml`; el contenedor lo lee en `/data/library.json`). El contrato del JSON está en [`docs/backend-json-import-plan.md`](./docs/backend-json-import-plan.md) §3 y el ejemplo mínimo en [`docs/api.md`](./docs/api.md).

3. **Reset único al pasar al esquema JSON-first** (el esquema nuevo no es compatible con la base anterior; perder `watch_state` existente):

   ```bash
   docker compose down
   rm -f data/library.db data/library.db-wal data/library.db-shm
   rm -rf data/thumbnails
   docker compose up -d --build
   ```

   Si es una instalación nueva, basta con `docker compose up -d --build`.

4. Verificar la salud, la importación y el estado:

   ```bash
   curl http://192.168.1.71:8081/api/health
   curl -X POST http://192.168.1.71:8081/api/import
   curl http://192.168.1.71:8081/api/import/status
   ```

   Con `IMPORT_ON_STARTUP=true` (default) la importación también corre al arrancar si el archivo existe. Si el JSON falta, el backend arranca con la biblioteca vacía y deja un warning; si es inválido, arranca en modo degradado y el error queda visible en `GET /api/import/status` (`lastError`) sin tumbar el proceso.

Notas:

- Las rutas relativas se resuelven bajo la carpeta de `library.json` (`/data` en el contenedor) y las absolutas tal cual (deben existir dentro del contenedor; montar el host en la misma ruta vía `MEDIA_ROOT`). Las rutas inexistentes se importan con `available=0` y warning; la aplicación nunca modifica los archivos de medios.
- El volumen `./data` (junto al `docker-compose.yml`) guarda `library.json`, la base SQLite (`library.db`), la caché de thumbnails y los medios declarados en el JSON. `POST /api/import` es un espejo absoluto: items ausentes del JSON se borran de SQLite (no del disco) y `items: []` vacía la biblioteca.
- **Advertencia de seguridad**: no hay autenticación. Mantené el puerto 8081 solo en la LAN/Tailscale; no redirijas puertos desde internet ni lo expongas fuera de tu red de confianza.
- El frontend actual todavía apunta a `/api/scan`; debe migrarse a `POST /api/import` y `GET /api/import/status` (ver pendientes en el contrato de API).

## Frontend

La URL del backend se define al compilar/iniciar la app con `EXPO_PUBLIC_API_URL`; si no se define, la app usa `http://192.168.1.71:8080`. En el servidor, apuntar a su IP en la LAN (el compose expone 8081 en el host):

```bash
cd frontend
EXPO_PUBLIC_API_URL=http://192.168.1.71:8081 npm start
```

Comandos desde `frontend/`:

```bash
npm start          # servidor de desarrollo (imprime el QR para Expo Go)
npm run android    # abrir en Android
npm run ios        # abrir en iOS
npm run web        # abrir en el navegador
npx tsc --noEmit   # verificar tipos
```

El backend debe ser accesible desde el teléfono (misma LAN/Wi-Fi o Tailscale): si el teléfono no resuelve la IP/puerto configurados, la app mostrará errores de conexión en **Ajustes** (salud del servidor).

## Desarrollo backend local (sin Docker)

Desde `backend/`, con `ffmpeg`/`ffprobe` instalados en el host:

```bash
DATABASE_URL="sqlite:///tmp/opencode/library.db?mode=rwc" \
THUMB_CACHE_DIR="/tmp/opencode/thumbnails" \
LIBRARY_JSON_PATH="/ruta/a/tus/videos/library.json" \
BIND_ADDR="127.0.0.1:8080" \
cargo run
```

Para una base local nueva, borrar el `library.db` existente (el esquema cambió) y colocar un `library.json` válido; luego `curl -X POST http://127.0.0.1:8080/api/import`. Las demás variables de entorno (`THUMB_WIDTH`, `IMPORT_ON_STARTUP`, `CLEAR_THUMB_CACHE_ON_IMPORT`, `RUST_LOG`, etc.) están documentadas en `docs/plan.md` §6.3 y en `backend/.env.example`.

Verificación:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Estructura del repo

```
backend/            API Rust/Axum + SQLite (Dockerfile, migraciones, módulos)
frontend/           App Expo SDK 58 (rutas en src/app, UI en src/components)
docs/               plan.md (diseño), api.md (contrato HTTP) y backend-json-import-plan.md (contrato del JSON)
docker-compose.yml  Despliegue del backend en el servidor
.env.example        Plantilla del host (MEDIA_ROOT)
```
