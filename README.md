# self-hosting-media

Biblioteca multimedia autoalojada para ver series, películas, anime y shorts desde el teléfono. El backend escanea un volumen de medios en el servidor, guarda los metadatos en SQLite y sirve los videos con soporte de `Range` (seek) y thumbnails; la app muestra la biblioteca en grilla, el detalle con reproductor, «Continuar viendo» y un feed vertical de shorts.

Sin usuarios ni autenticación: está pensado para una red de confianza (LAN o Tailscale). **No exponer el servicio fuera de la LAN**: cualquiera con acceso a la URL puede ver el catálogo, disparar escaneos y editar metadatos.

## Arquitectura

- **Backend** (`backend/`): Rust + Axum con SQLite vía `sqlx` (migraciones embebidas en `backend/migrations/`). Escanea `MEDIA_ROOT` con `ffprobe`, genera thumbnails/banners con `ffmpeg` (caché en disco con ETag/304) y sirve el streaming. El volumen de medios se monta **read-only**: la app nunca escribe ni borra archivos de video; borrar un media solo elimina su fila.
- **Frontend** (`frontend/`): Expo SDK 58 + Expo Router + NativeWind (Tailwind) + TanStack Query. Habla con el backend por HTTP; la URL se configura con `EXPO_PUBLIC_API_URL` (ver abajo).
- **Despliegue**: `docker-compose.yml` en la raíz levanta el backend con la imagen de `backend/Dockerfile` (multi-stage; la imagen final ya incluye `ffmpeg`/`ffprobe`).

Diseño completo en [`docs/plan.md`](./docs/plan.md) y contrato HTTP en [`docs/api.md`](./docs/api.md).

## Requisitos

- **Servidor**: Docker + Docker Compose. La imagen incluye `ffmpeg` y `ffprobe`; no hace falta instalarlos en el host.
- **Desarrollo frontend**: Node.js 22+ y npm (el proyecto usa npm; no hay `bun.lock`).
- **Desarrollo backend**: Rust/cargo (edición 2024) y `ffmpeg`/`ffprobe` en el host para escaneo y thumbnails.

## Despliegue en el servidor (192.168.1.71)

1. Crear el archivo `.env` en la raíz a partir de `.env.example` y definir `MEDIA_ROOT` con la ruta del host donde están los videos:

   ```bash
   cp .env.example .env
   # editar .env: MEDIA_ROOT=/ruta/host/a/los/videos
   ```

2. Levantar el servicio:

   ```bash
   docker compose up -d --build
   ```

3. Verificar la salud del backend:

   ```bash
   curl http://192.168.1.71:8080/api/health
   ```

   Debe responder con `"status": "ok"`.

Notas:

- `MEDIA_ROOT` debe existir en el host. En el compose se monta como `:/media:ro`, así que la aplicación jamás modifica los archivos.
- El volumen `./data` (junto al `docker-compose.yml`) guarda la base SQLite (`library.db`) y la caché de thumbnails. Respaldarlo o borrarlo con cuidado: borrarlo después de escanear obliga a re-escanear todo.
- **Advertencia de seguridad**: no hay autenticación. Mantené el puerto 8080 solo en la LAN/Tailscale; no redirijas puertos desde internet ni lo expongas fuera de tu red de confianza.
- Para disparar el primer escaneo, abrir la app → **Ajustes** → «Escanear biblioteca» (o `POST /api/scan`).

## Frontend

La URL del backend se define al compilar/iniciar la app con `EXPO_PUBLIC_API_URL`; si no se define, la app usa `http://192.168.1.71:8080`. En el servidor, apuntar a su IP en la LAN:

```bash
cd frontend
EXPO_PUBLIC_API_URL=http://192.168.1.71:8080 npm start
```

Comandos desde `frontend/`:

```bash
npm start          # servidor de desarrollo (imprime el QR para Expo Go)
npm run android    # abrir en Android
npm run ios        # abrir en iOS
npm run web        # abrir en el navegador
npx tsc --noEmit   # verificar tipos
```

El backend debe ser accesible desde el teléfono (misma LAN/Wi-Fi o Tailscale): si el teléfono no resuelve `192.168.1.71:8080`, la app mostrará errores de conexión en **Ajustes** (salud del servidor).

## Desarrollo backend local (sin Docker)

Desde `backend/`, con `ffmpeg`/`ffprobe` instalados en el host:

```bash
DATABASE_URL="sqlite:///tmp/opencode/library.db?mode=rwc" \
MEDIA_ROOT="/ruta/a/tus/videos" \
THUMB_CACHE_DIR="/tmp/opencode/thumbnails" \
BIND_ADDR="127.0.0.1:8080" \
cargo run
```

Las demás variables de entorno (`THUMB_WIDTH`, `SCAN_MAX_DEPTH`, `RUST_LOG`, etc.) están documentadas en `docs/plan.md` §6.3.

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
docs/               plan.md (diseño) y api.md (contrato HTTP)
docker-compose.yml  Despliegue del backend en el servidor
.env.example        Plantilla de variables del host (MEDIA_ROOT)
```
