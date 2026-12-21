# Plan — Biblioteca multimedia autoalojada

Aplicación para ver series, películas, videos y shorts alojados en el servidor
`192.168.1.71`, con seguimiento de lo que estás viendo y un catálogo que se
alimenta escaneando una carpeta de medios configurada en `SCAN_ROOT`.

## 1. Alcance

Incluido en la v1:

- Backend Rust + Axum con SQLite vía `sqlx` (migraciones embebidas en
  `backend/migrations/`).
- Ingesta del catálogo escaneando `SCAN_ROOT` (obligatoria): recorre
  directorios y arma contenedores con videos agregados automáticamente.
- Importación manual (`POST /api/import`), al arrancar
  (`IMPORT_ON_STARTUP`) y watcher con debounce (`WATCH_LIBRARY`). Las
  importaciones exitosas notifican por SSE en `GET /api/events`.
- Streaming de video con `Range`/`If-Range`, ETag y `HEAD`; thumbnails y
  banners con sidecars, fallback de episodios y generación con `ffmpeg` en
  caché.
- Frontend Expo SDK 58 + Expo Router + NativeWind:
  - **Inicio**: grilla de videos (`includeContainers=false`), búsqueda por
    tags y fila «Continuar viendo».
  - **Biblioteca**: búsqueda y filtro por tag. Sin tag lista entidades de nivel
    superior (`/api/library`); con tag activo muestra solo contenedores
    (`onlyContainers=true`).
  - **Detalle**: banner, episodios/colecciones agrupados por temporada,
    sinopsis, enlace externo de calificación y acciones de visto, favorito y
    abandonado. Al tocar un video se abre el reproductor a pantalla completa,
    sin pasar por la ficha del detalle.
  - **Shorts**: feed vertical paginado con autoplay y orden aleatorio estable
    opcional por `seed`.
  - **Ajustes**: URL editable del backend (se guarda en el dispositivo con
    AsyncStorage), salud/versión, orden de shorts y qué contenedores se
    muestran en Inicio, Biblioteca, Shorts y «Continuar viendo».
- Docker Compose para desplegar el backend en `192.168.1.71`.
- Sin usuarios ni autenticación: red de confianza (LAN/Tailscale).

Fuera de alcance (v1): transcodificación, HLS, subtítulos propios, multiusuario,
recomendaciones, escritura sobre los archivos de medios y edición de metadatos
desde la API (`PATCH`/`DELETE /api/media/{id}` no existen). Los metadatos del
catálogo se cambian en la fuente y se reimportan; el único estado escribible
desde la API es `watch-state`.

## 2. Decisiones de arquitectura

| Tema | Decisión | Motivo |
| --- | --- | --- |
| Base de datos | SQLite + `sqlx` con migraciones embebidas | Un solo nodo; SQL en `snake_case`, JSON en `camelCase`. |
| Fuente del catálogo | `SCAN_ROOT` obligatorio | Única fuente: estructura de carpetas y archivos de video. La API siempre lee SQLite. |
| Identidad del media | `path` único (ruta absoluta canonical) | Conserva `id`, `created_at` y `watch_state` entre reimportaciones mientras el `path` no cambie. |
| Jerarquía | `parent_id` + `is_container`; temporadas en `season_number` y tabla `seasons` | Contenedores con hijos directos y episodios; `/api/library` filtra entidades de nivel superior. |
| Metadata | Solo lectura desde la API; se reimporta desde la fuente | No hay `PATCH`/`DELETE /api/media/{id}`. `items: []` vacía la biblioteca en SQLite sin tocar archivos. |
| Ingesta automática | Watcher con debounce y SSE `/api/events` | El backend reimporta al cambiar la fuente y el frontend invalida sus queries. |
| Streaming | Backend sirve el archivo con `Range` y ETag | El cliente solo conoce URLs del backend; no expone rutas del host. |
| Thumbnails | Sidecars (`poster.*`/`banner.*`/etc.), fallback de episodios y `ffmpeg` + caché en disco | Reutiliza caché single-flight, ETag/304 y falla cacheada. |
| Frontend | Expo SDK 58, Expo Router, NativeWind, TanStack Query, `expo-video`, `expo-image` | `expo-video` es el módulo oficial para reproducción en SDK 58. |
| Shorts | `is_container=0`, disponibles y `duration_secs < 480` | El feed es paginado y reutiliza el mismo resumen de media; `seed` da orden aleatorio estable. |
| Contenedores visibles | Preferencia en memoria (`excludedContainerIds`) enviada como `excludeContainerIds` en listados, shorts, continue-watching y tags | Oculta un contenedor y todo su subárbol en toda la app sin borrar datos ni impedir volver a mostrarlo desde Ajustes; los hermanos siguen visibles. |
| Auth | Ninguna; CORS permisivo | Mismo criterio de red de confianza. No exponer fuera de LAN/Tailscale. |

## 3. Estructura del repositorio

```
self-hosting-media/
├── backend/
│   ├── Cargo.toml
│   ├── Dockerfile
│   ├── docker-entrypoint.sh
│   ├── .dockerignore
│   ├── .env.example
│   ├── migrations/0001_init.sql, 0002_rename_source_hash.sql
│   └── src/
│       ├── main.rs
│       ├── app.rs
│       ├── config.rs
│       ├── state.rs
│       ├── core/{db,error,mod}.rs
│       └── modules/
│           ├── health/
│           ├── media/          # routes, store, models, query/{filters,sql}, shared/{models,params,tags}
│           ├── stream/         # range, content-type, ETag, resolución
│           ├── thumbnail/      # routes, artwork, resolve, response, models, generate, cache/{key,locks,markers,prune,render}
│           ├── import/         # routes, service, status, runtime, models, store/{prepare,persist,media,runs}
│           ├── watch/          # routes, body, continue_watching, models, store
│           ├── shorts/         # feed paginado con seed opcional
│           ├── scan.rs         # recorrido de SCAN_ROOT y catálogo de contenedores/videos
│           ├── autoimport/     # watcher, paths, debounce
│           └── events.rs       # SSE de importaciones
├── frontend/
│   ├── app.json
│   ├── package.json
│   ├── package-lock.json
│   ├── __tests__/              # tests unitarios de utils
│   └── src/
│       ├── app/
│       │   ├── _layout.tsx
│       │   ├── (tabs)/{_layout,index,library,shorts,settings}.tsx
│       │   ├── media/[id].tsx
│       │   └── player/[id].tsx
│       ├── components/{ui,media,player}/
│       ├── hooks/
│       ├── utils/{api,format,media,cn}.ts
│       ├── config/{env,texts}.ts
│       ├── context/app-preferences.tsx
│       └── global.css
├── docs/
│   ├── plan.md
│   ├── api.md
│   ├── refactor-plan.md
│   └── archive/                # documentos históricos
├── docker-compose.yml
├── .env.example
└── README.md
```

## 4. Modelo de datos

Esquema vigente: `backend/migrations/0001_init.sql` más
`backend/migrations/0002_rename_source_hash.sql` (renombra `import_runs.json_hash`
a `source_hash`):

```sql
CREATE TABLE media (
  id             INTEGER PRIMARY KEY,
  path           TEXT NOT NULL UNIQUE,
  title          TEXT NOT NULL,
  description    TEXT,
  rating_url     TEXT,
  thumbnail_path TEXT,
  banner_path    TEXT,
  duration_secs  REAL,
  size_bytes     INTEGER,
  mtime          INTEGER,
  year           INTEGER,
  episode_number INTEGER,
  season_number  INTEGER,
  parent_id      INTEGER REFERENCES media(id) ON DELETE CASCADE,
  is_container   INTEGER NOT NULL DEFAULT 0,
  available      INTEGER NOT NULL DEFAULT 1,
  created_at     TEXT NOT NULL DEFAULT (datetime('now')),
  updated_at     TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX media_parent_idx ON media(parent_id);
CREATE INDEX media_season_idx ON media(parent_id, season_number, episode_number);

CREATE TABLE tags (
  id   INTEGER PRIMARY KEY,
  name TEXT NOT NULL UNIQUE
);

CREATE TABLE media_tags (
  media_id INTEGER NOT NULL REFERENCES media(id) ON DELETE CASCADE,
  tag_id   INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
  PRIMARY KEY (media_id, tag_id)
);

CREATE TABLE watch_state (
  media_id      INTEGER PRIMARY KEY REFERENCES media(id) ON DELETE CASCADE,
  position_secs REAL NOT NULL DEFAULT 0,
  duration_secs REAL,
  status        TEXT NOT NULL DEFAULT 'none'
                CHECK (status IN ('none','watching','watched','dropped')),
  favorite      INTEGER NOT NULL DEFAULT 0,
  updated_at    TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX watch_status_idx ON watch_state(status, updated_at DESC);

CREATE TABLE seasons (
  id            INTEGER PRIMARY KEY,
  series_id     INTEGER NOT NULL REFERENCES media(id) ON DELETE CASCADE,
  season_number INTEGER NOT NULL,
  title         TEXT,
  UNIQUE (series_id, season_number)
);

CREATE INDEX seasons_series_idx ON seasons(series_id, season_number);

CREATE TABLE import_runs (
  id         INTEGER PRIMARY KEY,
  started_at TEXT NOT NULL,
  ended_at   TEXT,
  source_hash TEXT,
  found      INTEGER NOT NULL DEFAULT 0,
  created    INTEGER NOT NULL DEFAULT 0,
  updated    INTEGER NOT NULL DEFAULT 0,
  removed    INTEGER NOT NULL DEFAULT 0,
  warnings   INTEGER NOT NULL DEFAULT 0,
  errors     INTEGER NOT NULL DEFAULT 0,
  expanded   INTEGER NOT NULL DEFAULT 0,
  status     TEXT NOT NULL DEFAULT 'running'
             CHECK (status IN ('running','ok','error')),
  message    TEXT
);
```

Notas del modelo:

- No existe columna `kind` ni `kind_source`: la API no filtra por tipo. Los
  shorts se derivan de `is_container=0`, `available=1`,
  `duration_secs IS NOT NULL` y `duration_secs < 480`.
- `path` es único y guarda la ruta absoluta canonical de cada directorio o
  archivo encontrado bajo `SCAN_ROOT`.
- Si una ruta desaparece o no tiene el tipo esperado entre el escaneo y la
  preparación, la fila se importa con `available=0` y suma un warning; las
  filas ausentes en el escaneo se eliminan en la persistencia.
- `duration_secs` se reutiliza de la importación previa cuando el `mtime`
  coincide; si no, se consulta con `ffprobe` (timeout de 10 s) y si falla queda
  `NULL`. El resto de metadatos opcionales (`description`, `rating_url`,
  `year`, `season_number`, `episode_number`, `thumbnail_path`, `banner_path`)
  quedan `NULL` tras una importación por escaneo.
- `watch_state.status` se deriva en `PUT`: `watching` con progreso menor al
  95 %, `watched` al llegar al 95 % o si ya estaba `watched`; `PATCH` permite
  cambiar estado manualmente y favorito.
- `available` de un contenedor es `true` si tiene episodios disponibles cuando
  conoce sus hijos; su `progressPct` y `watchStatus` propios se combinan con
  los de sus hijos directos según las reglas de la sección 7.1.

## 5. Ingesta del catálogo

### 5.1 Escaneo de `SCAN_ROOT`

`SCAN_ROOT` es obligatorio y debe apuntar a un directorio existente. Se recorre
recursivamente y se crea un contenedor (`is_container=true`) por cada
subdirectorio que no esté ignorado. Se ignoran entradas ocultas (`.`),
`@eaDir` y `#recycle`; se siguen symlinks y se evitan ciclos por
canonicalización.

- El `title` de cada contenedor es el último segmento de la ruta con `_` y `.`
  reemplazados por espacios. Los `tags` son todos los segmentos relativos de la
  ruta con el mismo formateo. El `parent_path` es el directorio padre si hay
  profundidad mayor a 1; los contenedores de primer nivel quedan sin padre.
- Se generan items de video para archivos con extensión `mp4`, `mkv`, `webm`,
  `mov`, `avi`, `m4v`, `ogv` o `ts` (sin distinguir mayúsculas) dentro de
  subdirectorios, ignorando nombres ocultos y archivos con sufijo `.part`,
  `.tmp` o `.!qb`.
- Cada video hereda los tags del contenedor, usa el nombre del archivo sin
  extensión con `_` y `.` reemplazados por espacios como `title`, cuelga del
  contenedor como `parent_path` y cuenta en `expanded`.
- Los archivos de video sueltos directamente en `SCAN_ROOT` no se crean como
  items independientes; deben estar dentro de alguna subcarpeta.
- Si `SCAN_ROOT` no existe o no es un directorio, la importación responde
  `500 internal`.

### 5.2 Preparación y persistencia

`modules/import/store/` separa preparación (`prepare.rs`) y persistencia
(`persist.rs`, `media.rs`, `runs.rs`):

1. **Preparación**: ejecuta el escaneo, revisa el filesystem de cada item
   (`available`, `size_bytes`, `mtime`, warning) y completa `duration_secs` con
   la duración previa si el `mtime` coincide o, si no, con `ffprobe`.
2. **Persistencia**: en una transacción SQLite ordena padres antes que hijos y
   hace upsert por `path`. Las filas existentes conservan `id`, `created_at` y
   `watch_state`; las nuevas usan `mtime` o el momento actual como
   `created_at`. Reemplaza tags por item, deja `seasons` vacía y elimina las
   filas cuyo `path` ya no aparece en la importación (cascade a tags,
   temporadas, `watch_state` e hijos). Registra la corrida en `import_runs`
   con `source_hash` = SHA-256 de las rutas generadas unidas por saltos de
   línea.
3. Si la persistencia falla, intenta registrar una corrida `status='error'`;
   los errores de escaneo no abren la transacción.
4. La respuesta incluye `found` (items preparados, contenedores + videos),
   `created`, `updated` (todos los existentes actualizados), `removed`,
   `expanded` (videos generados), `warnings`, `errors`, `durationMs` y
   `message`.
5. Las importaciones se serializan con un `AtomicBool` en memoria: una segunda
   solicitud concurrente responde `409 conflict`.

Al arrancar, si `IMPORT_ON_STARTUP=true`, se lanza una importación en segundo
plano. Si el escaneo falla, el error queda en `lastError` de
`GET /api/import/status` y el servidor sigue en modo degradado. Después de una
importación exitosa se limpia la caché de thumbnails si
`CLEAR_THUMB_CACHE_ON_IMPORT=true`.

### 5.3 Watcher y eventos

- Con `WATCH_LIBRARY=true`, `autoimport` observa `SCAN_ROOT` y las raíces de
  contenedores adicionales fuera de esa ruta. Reacciona a archivos de video y a
  directorios bajo `SCAN_ROOT`; ignora la caché de thumbnails. Aplica debounce
  de 2 s de quietud con máximo de 15 s y ejecuta `run_import`, actualizando los
  watches si aparecen contenedores nuevos.
- Cada importación exitosa publica un evento en el canal broadcast interno, que
  `GET /api/events` expone como SSE (`event: import-finished`, `id: runId`,
  `data` con `runId`, `found`, `created`, `updated`, `removed`, `expanded`,
  `warnings`). Las importaciones fallidas no emiten evento. El frontend
  (`useImportEvents`) se reconecta cada 3 s e invalida todas las queries al
  recibir un `runId`.

## 6. API HTTP

Contrato detallado en [`api.md`](./api.md). Resumen:

| Método | Ruta | Uso |
| --- | --- | --- |
| GET | `/api/health` | Salud de SQLite y directorio base del catálogo. |
| GET | `/api/media` | Listado con filtros, orden y paginación. |
| GET | `/api/media/{id}` | Detalle con episodios, temporadas, tags y watch state. |
| GET/HEAD | `/api/media/{id}/stream` | Video con `Range`, ETag y `If-Range`. |
| GET | `/api/media/{id}/thumbnail` | Thumbnail con `w` opcional y ETag/304. |
| GET | `/api/media/{id}/banner` | Banner 1280×720 con ETag/304. |
| PUT | `/api/media/{id}/watch-state` | Reportar progreso (deriva `watching`/`watched`). |
| PATCH | `/api/media/{id}/watch-state` | Cambiar estado/favorito manualmente. |
| GET | `/api/library` | Entidades de nivel superior; mismos filtros que media. |
| GET | `/api/library/containers` | Contenedores raíz y anidados con `parentId` para el árbol de Ajustes. |
| GET | `/api/library/{id}` | Detalle de entidad con temporadas. |
| GET | `/api/library/{id}/seasons` | Solo el array de temporadas. |
| GET | `/api/tags` | Tags con conteo. |
| GET | `/api/shorts` | Feed de videos cortos con paginación y `seed`. |
| GET | `/api/continue-watching` | Episodios/contenedores en curso. |
| POST | `/api/import` | Reimportar escaneando `SCAN_ROOT`. |
| GET | `/api/import/status` | Último error, estado en curso y última corrida. |
| GET | `/api/events` | Stream SSE de importaciones terminadas. |

No existen `PATCH`, `PUT` ni `DELETE` sobre `/api/media/{id}` para metadatos.
El endpoint raíz `/` devuelve nombre, versión y lista de endpoints.

## 7. Backend: reglas de consulta y reproducción

### 7.1 Media y biblioteca

- `MediaSummary` incluye `favorite` (derivado de `watch_state.favorite`) y
  calcula siempre URLs versionadas:
  `thumbnailUrl` y `posterUrl` apuntan a `/api/media/{id}/thumbnail?v={mtime}-{size}`
  y `backdropUrl` a `/api/media/{id}/banner?v={mtime}-{size}`. `MediaDetail`
  agrega `bannerUrl` sin versión.
- Filtros de `/api/media`: `tag` repetible (AND, sin distinguir mayúsculas),
  `q` en título/descripción con escape de comodines LIKE, `status`, `favorite`,
  `parentId`, `includeContainers` (default `true`), `onlyContainers` (default
  `false`), `topLevel` (default `false`), `folder`, `excludeContainerIds`
  repetible, `sort` (`added` por defecto, `title`, `year`, `lastWatched`),
  `order` (`desc` por defecto / `asc`), `page` (≥ 1, default 1) y `pageSize`
  (1..100, default 40). Parámetros desconocidos se ignoran.
- `folder` acepta `__root__` (archivos sin `/` en el path), `folders` (archivos
  directos bajo `folders/`) o un prefijo (`folder` exacto o `folder/...`).
- `excludeContainerIds` excluye cada contenedor indicado y todos sus
  descendientes (subárbol por `parent_id`, expandido antes de consultar); se
  deduplica y los valores que no sean enteros positivos devuelven `400`. Los
  contenedores hermanos permanecen visibles.
- `/api/library` fuerza `topLevel=true` sobre el mismo parser y filtros;
  `/api/library/containers` lista todos los contenedores (`is_container=1`),
  raíz y anidados, con `parentId` para que Ajustes arme el árbol, sin aplicar
  `excludeContainerIds` para seguir mostrando los ocultos.
- Conteos de contenedor: `episodeCount` y `seasonCount` salen de sus hijos
  directos. `available` del contenedor es verdadero si tiene algún hijo
  disponible (o su propio `available` si no tiene hijos). `progressPct` usa el
  watch state propio del contenedor si tiene duración de reproducción; si no,
  es el promedio del progreso de sus hijos directos. `watchStatus` usa el
  estado propio si no es `none`; si no, `watching` si algún hijo está
  `watching`, `watched` si todos los hijos están `watched`, `watching` si hay
  alguno `watched`, y `none` en caso contrario.
- El detalle devuelve `episodes` con los hijos directos (ordenados por
  temporada, episodios numerados antes que sin número y, entre estos últimos,
  por fecha de creación descendente) y `seasons` agrupadas solo si el item es
  contenedor; las especiales (`seasonNumber=0`) van al final. `title` de
  temporada está reservado y actualmente se devuelve `null`.
- `/api/library/{id}/seasons` devuelve directamente el array de temporadas.
- `/api/tags` devuelve tags con al menos un media asociado, ordenados por
  `count DESC` y luego nombre; acepta `favorite` (`true`/`false`/`1`/`0`) para
  contar solo medios favoritos o no favoritos, y `excludeContainerIds`
  repetible para contar solo asociaciones de media fuera del subárbol de los
  contenedores excluidos.

### 7.2 Watch state y continue watching

- `PUT /api/media/{id}/watch-state` exige `positionSecs ≥ 0` y
  `durationSecs > 0`. Si `positionSecs < 5` no modifica nada y devuelve el
  estado existente o el default. Si no, conserva `favorite` y deriva
  `watched` cuando `positionSecs ≥ 0.95 * durationSecs` o el estado previo ya
  era `watched`; en caso contrario `watching`. Nunca baja de `watched` a
  `watching` por un `PUT`.
- `PATCH /api/media/{id}/watch-state` acepta `status` (`none`, `watching`,
  `watched`, `dropped`) y/o `favorite` (bool). `status: "none"` sin
  `favorite: true` borra la fila de `watch_state`; `status: "none"` con
  `favorite: true` reinicia el progreso y mantiene el favorito. Un body vacío
  devuelve el estado actual/default sin escribir.
- `GET /api/continue-watching` devuelve items `available=1`,
  `status='watching'`, con duración y `0 < positionSecs < durationSecs * 0.95`,
  ordenados por `updated_at DESC`. Incluye media sueltos y contenedores en
  curso; por cada contenedor en curso agrega como candidato su episodio hijo
  disponible más reciente en curso. Deduplica por id y aplica `limit` (1..50,
  default 20). Acepta `excludeContainerIds` repetible y aplica el filtro tanto
  a candidatos como a la búsqueda del episodio hijo de cada contenedor.

### 7.3 Shorts

- Universo: `is_container=0`, `available=1`, `duration_secs IS NOT NULL` y
  `duration_secs < 480`. No depende de `kind`; cualquier video corto disponible
  entra al feed salvo que pertenezca al subárbol de un contenedor excluido.
- Query: `page` (≥ 1, default 1), `pageSize` (1..30, default 10), `seed`
  opcional y `excludeContainerIds` repetible.
- Sin `seed` ordena por `created_at DESC, id DESC` y pagina en SQL. Con `seed`
  ordena de forma determinística por un hash FNV-1a de `seed` combinado con el
  `id` y luego pagina en memoria. Devuelve `items`, `total`, `page`, `pageSize`
  y `hasMore`.

### 7.4 Streaming (`/api/media/{id}/stream`)

- Requiere fila existente, `is_container=0` y `available=1`; resuelve la ruta
  guardada (absoluta bajo `SCAN_ROOT`) y exige que sea un archivo. Errores: `404` para id inexistente, contenedor, no disponible o
  archivo ausente; `403` si falta permiso; `500` si falla la resolución.
- Sin `Range` (o con rango inválido/múltiple/unidad distinta de `bytes`)
  responde `200` completo. Con un rango válido responde `206` y
  `Content-Range`; soporta `bytes=start-end`, `bytes=start-` y sufijo
  `bytes=-N`; los rangos insatisfacibles responden `416` con
  `Content-Range: bytes */{size}`.
- `If-None-Match` coincide con el ETag → `304` (acepta listas, `W/` y `*`).
  `If-Range` solo se respeta si coincide con el ETag vigente; si no, se sirve
  el archivo completo.
- Headers: `Accept-Ranges: bytes`, `ETag` estable por path + mtime en
  nanosegundos + tamaño, `Cache-Control: private, max-age=86400`,
  `Content-Disposition: inline; filename*=UTF-8''...` y `Content-Type` según
  extensión (`mp4`, `mkv`, `webm`, `mov`, `avi`, `m4v`, `ogv`, `ts`).
  `HEAD` devuelve los mismos headers sin body.

### 7.5 Thumbnails y banners

- `GET /api/media/{id}/thumbnail?w=320` acepta `w` entre 64 y 1024 (default
  `THUMB_WIDTH`, 320); un valor inválido responde `400`. Banner ignora `w` y
  usa 1280×720 (recorte 16:9).
- Resolución para un media no contenedor:
  1. `thumbnail_path` / `banner_path` guardados en SQLite (hoy `NULL` tras
     escanear), resueltos desde `SCAN_ROOT` o como ruta absoluta, si el archivo
     existe y no está vacío.
  2. Sidecar en el directorio del archivo: thumbnail busca `poster.*`,
     `cover.*`, `folder.*` (`jpg`, `jpeg`, `png`, `webp`); banner busca
     `banner.*` y `backdrop.*`.
  3. Si no hay sidecar y es un video, frame generado con `ffmpeg` y cacheado.
- Para contenedores intenta sidecar en el directorio del contenedor, luego
  video/sidecar de hasta 4 hijos directos no contenedor disponibles y luego
  hasta 8 descendientes no contenedor disponibles; prueba candidatos en orden
  y devuelve el primero que resuelva. Si ninguno sirve, `404`.
- Artwork explícito y sidecars devuelven el archivo tal cual con
  `ETag` de archivo, `Cache-Control: public, max-age=300, must-revalidate` y
  `X-Content-Type-Options: nosniff`; `If-None-Match` (listas, `W/`, `*`) →
  `304`. Thumbnails/banners generados se cachean en `THUMB_CACHE_DIR` con
  clave por path, mtime, tamaño, ancho y variante; escritura atómica `.tmp` +
  rename, single-flight por clave, semáforo `THUMB_CONCURRENCY` y poda FIFO
  hasta `THUMB_CACHE_MB`.
- El thumbnail generado escala sin superar el ancho pedido (`min(original,
  width)`); el banner escala y recorta a 1280×720. Si `ffmpeg` falla responde
  `503` y cachea la falla: 5 minutos para fallos deterministas y 60 segundos
  para timeouts/transitorios.

## 8. Frontend

### 8.1 Pantallas

- **Inicio** (`(tabs)/index.tsx`): grilla responsive (2/3/5 columnas según
  ancho), chips de tags, «Continuar viendo» arriba, búsqueda de videos con
  debounce de 300 ms, scroll infinito y refresh. Consulta `/api/media` con
  `includeContainers=false` y `q` cuando hay búsqueda, por lo que solo muestra
  videos. Al tocar un video abre el reproductor a pantalla completa. Respeta
  los contenedores ocultos en `excludeContainerIds` (videos, «Continuar
  viendo» y chips de tags).
- **Biblioteca** (`(tabs)/library.tsx`): búsqueda con debounce de 300 ms y chips
  de tags. Sin tag ni búsqueda consulta `/api/library` (entidades de nivel
  superior); con tag y sin búsqueda consulta `/api/media` con
  `onlyContainers=true`. Al buscar (con o sin tag) consulta `/api/media` sin
  `topLevel` ni `onlyContainers`, por lo que encuentra cualquier media de la
  biblioteca, incluidos episodios y elementos anidados. Muestra grilla de
  tarjetas de serie/contenedor y aplica `excludeContainerIds` en los listados y
  en los chips de tags. Los contenedores abren el detalle y los videos abren
  directamente el reproductor.
- **Favoritos** (`(tabs)/favorites.tsx`): pestañas de videos y colecciones
  favoritas, búsqueda con debounce de 300 ms y chips de tags limitados a las
  etiquetas presentes en los favoritos de la pestaña activa (`favorite=true`
  con `includeContainers=false` o `onlyContainers=true`) respetando
  `excludeContainerIds`.
- **Detalle** (`media/[id].tsx`): ruta de stack para contenedores con
  `DetailBanner`, botones de visto/favorito/abandonado, enlace externo de
  calificación, pestañas de colecciones/videos cuando corresponde, episodios
  agrupados por temporada y tarjetas de contenedores hijas. Si la ruta apunta a
  un video, redirige al reproductor. No muestra tags ni selector de tipo.
- **Reproductor** (`player/[id].tsx`): pantalla completa negra con
  `MediaPlayer`, autoplay y reanudación, con una interfaz transparente estilo
  YouTube sobre degradados superior e inferior: título y volver arriba;
  reproducir/pausar grande en el centro; y abajo metadatos, acciones sin fondo,
  barra de progreso roja en vivo y tiempo actual/total. La barra es táctil:
  tocarla o arrastrarla busca en el video (con tirador visible) como en Shorts.
  Un toque alterna los controles, el doble toque en el tercio
  izquierdo/derecho retrocede/adelanta 10 s con indicador visual, y el doble
  toque central alterna reproducción. Los controles se ocultan a los 3,5 s, se
  mantienen visibles en pausa y reaparecen al tocar la pantalla. La pantalla se
  mantiene en portrait por defecto y el botón de rotación arriba a la derecha
  permite girar manualmente entre horizontal y vertical; esa elección se
  mantiene al avanzar o retroceder en la secuencia aunque el siguiente video
  tenga otra proporción. Si el video pertenece a un contenedor, la secuencia de
  navegación es el orden de sus episodios (temporada/capítulo): los botones
  «Siguiente»/«Anterior» en el overlay (junto a las acciones de
  visto/favorito/abandonar) cambian de video, el deslizar vertical sobre la
  superficie del video avanza/repite al siguiente/anterior, y al terminar un
  video avanza al siguiente (el último vuelve al primero). Solo la página activa
  monta el reproductor nativo (`textureView`, para redibujar de inmediato al
  rotar); las páginas inactivas muestran el poster para no crear decodificadores
  simultáneos. Se abre directamente desde cualquier tarjeta o fila de video.
- **Shorts** (`(tabs)/shorts.tsx`): feed vertical paginado de `/api/shorts`
  con autoplay del ítem visible, carga anticipada del siguiente, reporte de
  progreso, `seed` aleatorio cuando el usuario activa el orden aleatorio y
  `excludeContainerIds` según los contenedores visibles. Cada short reutiliza
  la interfaz del reproductor: play/pausa central, doble toque lateral ±10 s
  con indicador visual, controles autoocultables a los 3,5 s, barra de
  progreso azul (`blue-500`) táctil y arrastrable con tirador, y metadatos con
  etiquetas (título, duración, estado, porcentaje visto y tags) junto a los
  botones de visto, favorito y abandonar. Mantiene además la pulsación larga
  para pausar y el swipe vertical del feed.
- **Ajustes** (`(tabs)/settings.tsx`): URL del backend editable con
  guardar/restaurar predeterminada, estado/versión de salud, orden aleatorio
  de shorts, árbol de contenedores de `/api/library/containers` en una sección
  plegable (colapsada por defecto, con `parentId`) y `Switch` para
  mostrar/ocultar cada uno, y versión de la app. Los hijos/descendientes de un
  contenedor oculto se muestran deshabilitados y ocultos (aunque su propio
  switch esté activo); al volver a mostrarlo recuperan su estado explícito.
  Los contenedores ocultos se guardan en `excludedContainerIds` y se envían
  como `excludeContainerIds` en todas las consultas de contenido. La
  importación se hace por API/watcher; no hay botón de importar en Ajustes.

### 8.2 Capa de datos

- `src/config/env.ts`: `DEFAULT_API_URL` desde `EXPO_PUBLIC_API_URL`, con
  fallback `http://192.168.1.71:8081` y barras finales eliminadas;
  `normalizeApiUrl(raw)` valida y normaliza URLs http/https; `setApiUrl` /
  `getApiUrl` mantienen la URL activa en memoria con la que se construyen
  todas las consultas y URLs de media.
- `src/utils/api.ts`: cliente `fetch` con `AbortController` y timeout de 10 s,
  errores normalizados a `ApiError` (`message`, `code`, `status`), funciones
  para health, media/library, `listLibraryContainers`, shorts,
  continue-watching, watch-state, tags y helpers `absoluteMediaUrl`,
  `mediaThumbnailUrl`, `mediaBannerUrl`, `mediaStreamUrl`.
- Hooks con TanStack Query: `useMediaList`, `useLibraryList`,
  `useLibraryContainers`, `useLibraryDetail`, `useMediaDetail`, `useShorts`,
  `useContinueWatching`, `usePutWatchState`, `usePatchWatchState`, `useTags` y
  `useImportEvents`. Los hooks de contenido leen `excludedContainerIds` de
  `useAppPreferences`, lo incluyen en la query key y lo envían como
  `excludeContainerIds`.
- `usePatchWatchState` invalida media, detalle, biblioteca, continue-watching,
  shorts y tags, para que el estado/favorito de cada short se refresque tras
  marcarlo. `useImportEvents` escucha `/api/events` por XHR streaming,
  se reconecta a los 3 s e invalida todas las queries cuando llega un evento
  con `runId`.
- `useAppPreferences` mantiene en memoria `shuffleShorts`,
  `excludedContainerIds` y `setContainerVisible(id, visible)`; al cambiar un
  contenedor las queries de contenido se recalculan con la nueva lista de
  exclusión. También expone `serverUrl` y `updateServerUrl(raw)`: la URL se
  persiste en AsyncStorage (`self-hosting-media.serverUrl`), se hidrata al
  iniciar la app (con fallback al valor por defecto si falta o es inválida) y
  las query keys y `useImportEvents` dependen de `serverUrl` para recargar
  datos y reconectar el SSE.
- Reproductor con `expo-video` (`useVideoPlayer`): la pantalla
  `player/[id].tsx` admite reanudación desde `watchState.positionSecs`, reporta
  progreso cada 10 s y al pausar/salir, y usa la URL de stream del backend. La
  secuencia vertical monta un único `MediaPlayer` activo (los vecinos son solo
  poster) y lo pausa/libera al cambiar de video para no agotar decodificadores
  ni acumular superficies. Los
  controles y la ficha se autoocultan a los 3,5 s, se mantienen en pausa y
  reaparecen al tocar la pantalla; la barra de progreso permite buscar tocando
  o arrastrando, el doble toque lateral busca ±10 s y el botón manual de rotación
  con el icono `screen-rotation` cambia entre vertical y horizontal con
  `expo-screen-orientation` (la app usa orientación `default`, fija portrait en
  el resto de pantallas y al salir del reproductor). El reproductor
  de shorts comparte los mismos controles (`player-controls.tsx`), con la
  barra en `blue-500`, etiquetas y acciones de visto/favorito/abandonar.

### 8.3 Tests

- Configuración `jest-expo` en `package.json` con preset `jest-expo` y alias
  `@/` → `src/`.
- `frontend/__tests__/format-test.ts`: duración y año.
- `frontend/__tests__/media-test.ts`: inicial, URLs de poster/banner,
  agrupado por temporada y etiqueta de episodio.
- `frontend/__tests__/api-test.ts`: resolución de URLs absolutas/relativas y
  helpers de thumbnail/banner/stream.
- `frontend/__tests__/env-test.ts`: validación/normalización de URLs y
  actualización de la URL activa y helpers de media.
- Comando: `npm test` (Jest 30, `jest-expo` 58, `@types/jest` 30).

## 9. Configuración por entorno

| Variable | Default backend | Notas |
| --- | --- | --- |
| `BIND_ADDR` | `0.0.0.0:8080` | Socket de escucha. |
| `DATABASE_URL` | `sqlite:///data/library.db?mode=rwc` | SQLite con WAL, busy timeout y foreign keys; crea directorio padre. |
| `THUMB_CACHE_DIR` | `/data/thumbnails` | Caché de thumbnails/banners generados; se crea al arrancar. |
| `SCAN_ROOT` | obligatorio (sin default en backend; `/srv/data/folders` en compose) | Carpeta de colecciones a escanear; no puede estar vacía. |
| `IMPORT_ON_STARTUP` | `true` | Importa al arrancar en segundo plano. |
| `WATCH_LIBRARY` | `true` | Activa watcher con debounce. |
| `CLEAR_THUMB_CACHE_ON_IMPORT` | `true` | Limpia caché de thumbnails tras importación exitosa. |
| `THUMB_WIDTH` | `320` | Rango 64–1024. |
| `THUMB_CACHE_MB` | `512` | Rango 1–10240 MiB. |
| `THUMB_CONCURRENCY` | `2` | Rango 1–8. |
| `THUMB_TIMEOUT_SECS` | `15` | Debe ser > 0. |
| `RUST_LOG` | `info` | Filtro de `tracing-subscriber`; no es validado por `Config`. |

Variables solo de Docker Compose (raíz `.env.example`):

- `API_PORT`: puerto del host publicado hacia el 8080 del contenedor (default
  `8081`).
- `MEDIA_ROOT`: ruta del host que se monta solo lectura en `/srv/data` dentro
  del contenedor (el backend no lee esta variable; ve `/srv/data`).
- El resto de variables del `.env` raíz se pasan al contenedor con defaults
  equivalentes a los de la tabla anterior.

## 10. Despliegue con Docker

`backend/Dockerfile` es multi-stage:

1. `rust:1-slim-bookworm` con `build-essential`/`pkg-config` compila
   `cargo build --release --locked` (solo copia `Cargo.toml`, `Cargo.lock`,
   `migrations/` y `src/`; `backend/.dockerignore` excluye `target/`, `.env` y
   bases locales).
2. `debian:bookworm-slim` instala `ffmpeg` (incluye `ffprobe`),
   `ca-certificates`, `curl` y `gosu`, crea el usuario `app` y usa
   `docker-entrypoint.sh`, que crea/chown `/data` y el directorio de caché y
   ejecuta el binario como `app`.

`docker-compose.yml` (raíz):

- Publica `${API_PORT:-8081}:8080`; dentro del contenedor el backend escucha
  en `0.0.0.0:8080`.
- Monta `./data:/data` (SQLite y thumbnails) y
  `${MEDIA_ROOT:-/srv/data}:/srv/data:ro` (medios, siempre solo lectura).
- Pasa todas las variables de configuración con defaults desde `.env` (ver
  `.env.example`); `SCAN_ROOT` usa `${SCAN_ROOT:-/srv/data/folders}`, es
  obligatoria y debe apuntar a una carpeta existente dentro del montaje.
- Healthcheck: `curl -fsS http://127.0.0.1:8080/api/health` cada 30 s
  (`curl` ya está en la imagen final).

Pasos típicos en `192.168.1.71`:

```bash
cp .env.example .env
# editar MEDIA_ROOT (ruta del host) y SCAN_ROOT
# (ruta dentro del contenedor, p. ej. /srv/data/folders).
docker compose up -d --build
curl -fsS http://192.168.1.71:8081/api/health
curl -fsS -X POST http://192.168.1.71:8081/api/import
curl -fsS http://192.168.1.71:8081/api/import/status
```

- Colocar colecciones con videos dentro de `$MEDIA_ROOT/folders` (o la carpeta
  indicada en `SCAN_ROOT`), que se ve como `/srv/data/folders` en el contenedor.
- Si se viene de un esquema anterior incompatible, borrar `data/library.db*` y
  `data/thumbnails` antes de arrancar; `./data` y `.env` están ignorados por
  git.
- **Advertencia de seguridad**: no hay autenticación; mantener el puerto en
  LAN/Tailscale y no exponerlo a internet.

## 11. Verificación

Backend (desde `backend/`):

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Frontend (desde `frontend/`):

```bash
npm test
npx tsc --noEmit
npm run lint
```

Prueba manual mínima:

1. Configurar `SCAN_ROOT`, ejecutar `POST /api/import` y revisar
   `GET /api/import/status`; con el watcher, agregar/cambiar un video y
   verificar que llega `import-finished` por `GET /api/events`.
2. En la app, verificar Inicio (videos y continuar viendo), Biblioteca
   (búsqueda/tags), detalle con reproducción y reanudación, y shorts con scroll
   y orden aleatorio.
3. Probar `PUT`/`PATCH` de watch-state y confirmar que `continue-watching`
   refleja el progreso.
4. Pedir `Range: bytes=0-1023` al stream (espera `206`) y `If-None-Match` a un
   thumbnail (espera `304`); verificar fallback de artwork en un contenedor.
5. Quitar un item de la fuente y reimportar: sus filas se eliminan de SQLite sin
   borrar archivos; una ruta inexistente queda `available=false` con warning.
