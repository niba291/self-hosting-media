# Contrato de API

Base: `http://192.168.1.71:8081/api` (el compose publica `${API_PORT:-8081}` en el host y el contenedor escucha en el puerto `8080`; en desarrollo local `BIND_ADDR` usa `0.0.0.0:8080`).

- JSON en `application/json` salvo streaming (`video/*`), imágenes (`image/*`) y eventos SSE (`text/event-stream`).
- Sin autenticación ni usuarios: pensado para LAN/Tailscale. CORS permisivo.
- Los campos JSON van en `camelCase`; las columnas SQL en `snake_case`.
- Los parámetros de query desconocidos se ignoran en los listados; los valores inválidos de parámetros conocidos responden `400 bad_request`.
- Errores con forma estable:

```json
{ "error": "not_found", "message": "media 42 not found" }
```

Códigos y estados HTTP:

| `error` | HTTP | Cuándo |
| --- | --- | --- |
| `bad_request` | 400 | Id/query/JSON/body inválido. |
| `forbidden` | 403 | Falta permiso al resolver/abrir un archivo de medios. |
| `not_found` | 404 | Ruta, media, archivo o thumbnail inexistente. |
| `method_not_allowed` | 405 | Método HTTP no soportado en la ruta. |
| `conflict` | 409 | Ya hay una importación en curso. |
| `service_unavailable` | 503 | Falla de generación con `ffmpeg` (cacheada) o health degradado. |
| `internal` | 500 | Error interno; el `message` público es siempre `"internal server error"`. |

Rutas desconocidas: `404` con `{ "error": "not_found", "message": "route not found" }`. Rutas conocidas con método incorrecto: `405` con `{ "error": "method_not_allowed", "message": "method not allowed" }`.

---

## Tipos base

No existe `kind` ni filtros por tipo: los shorts se derivan de la duración y las series/colecciones de `isContainer`.

```ts
type WatchStatus = 'none' | 'watching' | 'watched' | 'dropped';

interface Tag {
  id: number;
  name: string;
  count?: number;
}

interface LibraryContainer {
  id: number;
  title: string;
}

interface WatchState {
  positionSecs: number;
  durationSecs: number | null;
  status: WatchStatus;
  favorite: boolean;
  updatedAt: string;
}

interface MediaSummary {
  id: number;
  title: string;
  year: number | null;
  episodeNumber: number | null;
  seasonNumber: number | null;
  parentId: number | null;
  parentTitle: string | null;
  isContainer: boolean;
  available: boolean;
  durationSecs: number | null;
  description: string | null;
  thumbnailUrl: string | null;
  posterUrl: string | null;
  backdropUrl: string | null;
  episodeCount: number | null;
  seasonCount: number | null;
  tags: string[];
  progressPct: number;
  watchStatus: WatchStatus;
}

interface SeasonSummary {
  seasonNumber: number;
  title: string | null;
  episodes: MediaSummary[];
}

interface MediaDetail extends MediaSummary {
  path: string;
  ratingUrl: string | null;
  bannerUrl: string | null;      // /api/media/{id}/banner sin query de versión
  sizeBytes: number | null;
  watchState: WatchState;
  episodes: MediaSummary[];      // hijos directos
  seasons: SeasonSummary[];      // vacío si no es contenedor
}

interface PaginatedMedia {
  items: MediaSummary[];
  total: number;
  page: number;
  pageSize: number;
  hasMore: boolean;
}

interface ImportResult {
  runId: number;
  found: number;
  created: number;
  updated: number;
  removed: number;
  expanded: number;
  warnings: number;
  errors: number;
  durationMs: number;
  message: string | null;
}

interface ImportRunSummary {
  id: number;
  startedAt: string;
  endedAt: string | null;
  sourceHash: string | null;
  found: number;
  created: number;
  updated: number;
  removed: number;
  expanded: number;
  warnings: number;
  errors: number;
  status: 'ok' | 'error';
  message: string | null;
}
```

Notas de agregación de `MediaSummary`:

- `thumbnailUrl`/`posterUrl` y `backdropUrl` se versionan con `mtime` y `sizeBytes` (0 si faltan).
- En contenedores, `available` es `true` si tiene algún hijo directo disponible (o su propio `available` si no tiene hijos). `progressPct` usa el progreso propio del contenedor si registró duración de reproducción; si no, el promedio del progreso de sus hijos directos. `watchStatus` usa el estado propio si no es `none`; si no: `watching` si algún hijo está `watching`, `watched` si todos los hijos están `watched`, `watching` si hay algún `watched`, y `none` en caso contrario.
- `progressPct` se calcula con `watch_state.duration_secs` (no con la duración del archivo) y se redondea a un decimal; sin progreso registrado es `0`.

---

## GET `/` (raíz, fuera de `/api`)

```json
{
  "name": "self-hosting-media",
  "version": "0.1.0",
  "endpoints": [
    "/api/health",
    "/api/library",
    "/api/library/containers",
    "/api/library/{id}",
    "/api/library/{id}/seasons",
    "/api/media",
    "/api/media/{id}",
    "/api/media/{id}/stream",
    "/api/media/{id}/thumbnail",
    "/api/media/{id}/banner",
    "/api/media/{id}/watch-state",
    "/api/import",
    "/api/import/status",
    "/api/events",
    "/api/shorts",
    "/api/continue-watching",
    "/api/tags"
  ]
}
```

---

## GET `/api/health`

```json
{ "status": "ok", "version": "0.1.0", "database": "ok", "mediaRoot": "/srv/data/folders" }
```

- `200` si SQLite responde y `SCAN_ROOT` existe y es un directorio; si no, `503` con `status: "degraded"` y `database: "ok" | "error"`.
- `mediaRoot` informa el valor configurado de `SCAN_ROOT`.

---

## GET `/api/media`

Listado paginado con filtros.

| Parámetro | Tipo | Default | Notas |
| --- | --- | --- | --- |
| `tag` | string | — | Repetible; exige todas las tags (AND, sin distinguir mayúsculas). Se deduplica. |
| `q` | string | — | Busca en `title` y `description` con `LIKE` sin distinguir mayúsculas; `%` y `_` se tratan literalmente. |
| `status` | `none\|watching\|watched\|dropped` | — | Filtra por `watch_state.status`. |
| `favorite` | `true\|false\|1\|0` | — | Filtra por favorito (faltante = `false`). |
| `parentId` | number | — | Hijos directos del contenedor indicado. |
| `includeContainers` | bool | `true` | `false` oculta contenedores. |
| `onlyContainers` | bool | `false` | `true` muestra solo contenedores. |
| `topLevel` | bool | `false` | `true` filtra `parent_id IS NULL`. |
| `folder` | string | — | `__root__` (paths sin `/`), `folders` (directos bajo `folders/`), o prefijo `folder` exacto / `folder/...`. |
| `excludeContainerIds` | number | — | Repetible; excluye los contenedores indicados y todos sus descendientes (subárbol por `parent_id`). Los contenedores hermanos siguen visibles. |
| `sort` | `title\|added\|year\|lastWatched` | `added` | |
| `order` | `asc\|desc` | `desc` | |
| `page` | number | `1` | Debe ser ≥ 1. |
| `pageSize` | number | `40` | Entre 1 y 100. |

Ordenamiento:

- `added`: `created_at` y luego `id` (dirección indicada).
- `title`: `title COLLATE NOCASE` y luego `id`.
- `year`: nulos al final (`year IS NULL ASC`), luego `year` e `id`.
- `lastWatched`: sin watch-state al final (`ws.updated_at IS NULL ASC`), luego `ws.updated_at` e `id`.

Respuesta `200`:

```json
{
  "items": [ /* MediaSummary[] */ ],
  "total": 132,
  "page": 1,
  "pageSize": 40,
  "hasMore": true
}
```

Los media con `available=false` siguen apareciendo en el listado (el campo `available` lo indica).

---

## GET `/api/media/{id}`

`200` → `MediaDetail` para cualquier fila existente, aunque tenga `available=false` (no hay parámetro `includeMissing`). No es necesario que el id sea de nivel superior.

- `404` si el id no existe en SQLite; `400` si no es numérico.
- `episodes`: hijos directos (`parent_id = id`) ordenados por `COALESCE(seasonNumber, 1)`, episodios numerados antes que sin número y, entre los sin número, por `created_at DESC`; luego `episodeNumber` e `id` ascendentes.
- `seasons`: solo si el item es contenedor; agrupa `episodes` por `seasonNumber ?? 1`, con temporada `0` (especiales) al final. El `title` de cada temporada sale de la tabla `seasons` y actualmente se devuelve `null`.
- `watchState`: fila de `watch_state` o estado por defecto (`positionSecs: 0`, `durationSecs: null`, `status: "none"`, `favorite: false`, `updatedAt` = `updated_at` del media).

---

## GET/HEAD `/api/media/{id}/stream`

Sirve el archivo de video con `Range`.

- Requiere fila existente, `is_container=0`, `available=1`, archivo regular existente/resoluble.
- Errores: `400` id inválido; `404` fila inexistente, contenedor, no disponible, archivo ausente o ruta que no es archivo; `403` permiso denegado; `500` error interno al resolver/abrir.
- Sin `Range` (o con rango múltiple, unidad distinta de `bytes` o formato inválido) → `200` completo.
- Con rango válido (`bytes=start-end`, `bytes=start-`, `bytes=-suffix`) → `206` con `Content-Range: bytes start-end/size`. `end` se recorta al último byte; si `end < start` se sirve completo (`200`).
- Rango insatisfacible (`start >= size`, sufijo `0` o archivo vacío) → `416` con `Content-Range: bytes */{size}`.
- `If-None-Match` que coincide con el ETag → `304` (acepta listas, prefijo `W/` y `*`).
- `If-Range`: solo si coincide con el ETag vigente se honra `Range`; si no coincide se sirve completo `200`.
- `HEAD` devuelve los mismos headers sin body.

Headers:

```
Accept-Ranges: bytes
Content-Type: video/mp4 | video/x-matroska | video/webm | video/quicktime |
              video/x-msvideo | video/x-m4v | video/ogg | video/mp2t
ETag: "<sha256 de path|mtime_nanos|size>"
Cache-Control: private, max-age=86400
Content-Disposition: inline; filename*=UTF-8''<nombre codificado>
Content-Length: <bytes>            (200 y 206)
Content-Range: bytes a-b/total     (206 y 416)
```

La extensión que no corresponda a un video conocido usa `application/octet-stream`.

---

## GET `/api/media/{id}/thumbnail` y `/banner`

- `GET /api/media/{id}/thumbnail?w=320`: `w` opcional entre 64 y 1024 (default `THUMB_WIDTH`, normalmente 320); inválido → `400 bad_request`. Entra en la clave de caché de thumbnails generados.
- `GET /api/media/{id}/banner`: ignora `w`; las imágenes generadas son 1280×720 (recorte 16:9).

Resolución para un item no contenedor:

1. **Artwork explícito** `thumbnailPath`/`bannerPath` del catálogo, resuelto como `base.join(path)` (las rutas absolutas se usan tal cual). Debe existir, ser archivo y no estar vacío; si no, se ignora y sigue el fallback.
2. **Sidecar** en el directorio del archivo: para thumbnail `poster.*`, `cover.*`, `folder.*`; para banner `banner.*`, `backdrop.*` (`jpg`, `jpeg`, `png`, `webp`). Se usa el primero existente no vacío.
3. Si no hay sidecar y la extensión es de video, se genera el frame con `ffmpeg` y se cachea en `THUMB_CACHE_DIR`.

Para contenedores:

1. Artwork explícito del propio contenedor.
2. Sidecar en el directorio del contenedor (`canonicalize(base.join(path))`).
3. Hasta 4 hijos directos no contenedor disponibles (especiales al final, por temporada/episodio), y luego hasta 8 descendientes no contenedor disponibles, en ese orden. Para cada candidato se resuelve el archivo (si falla se prueba el siguiente) y se sirve su sidecar o, si es video, su frame generado. Se devuelve el primero que resuelva; si ninguno, `404`.

Headers de imágenes (también en `304` salvo `Content-Length`):

```
Content-Type: image/jpeg | image/png | image/webp | image/gif
Cache-Control: public, max-age=300, must-revalidate
ETag: "<sha256>"
X-Content-Type-Options: nosniff
Content-Length: <bytes>    (solo 200)
```

- El `Content-Type` sale de la extensión para artwork explícito/sidecar; los generados son `image/jpeg`.
- ETag de archivo explícito/sidecar: hash de `canonical_path|mtime_nanos|size`; ETag de generado: hash de la clave `path|mtime_secs|mtime_nanos|size|width|variant`.
- `If-None-Match` coincidente (listas, `W/`, `*`) → `304`.
- Errores: `400` id o `w` inválido; `404` media inexistente, `available=0`, item sin video/sidecar ni candidato para contenedor; `500` error interno; `503 service_unavailable` si `ffmpeg` falla.
- Las fallas de generación se cachean en disco: 5 minutos (`300 s`) para fallas deterministas (proceso falla o no produce salida) y 60 segundos para timeouts/fallas transitorias. La caché se poda por antigüedad (FIFO, excluyendo archivos de los últimos 60 s) hasta `THUMB_CACHE_MB`; cada clave usa single-flight y un semáforo de `THUMB_CONCURRENCY`.

---

## PUT `/api/media/{id}/watch-state`

Reporte periódico del reproductor.

```json
{ "positionSecs": 812.4, "durationSecs": 1440 }
```

- Requiere objeto JSON con `positionSecs` y `durationSecs` numéricos finitos; `positionSecs >= 0`, `durationSecs > 0`. Si no → `400`. Id inválido → `400`; media inexistente → `404`.
- Si `positionSecs < 5`: no escribe nada y devuelve el `WatchState` existente o el default (evita marcar «viendo» al abrir).
- Si no: conserva solo `favorite` del estado previo y deriva `status = "watched"` cuando `positionSecs >= 0.95 * durationSecs` o el estado previo ya era `watched`; en caso contrario `"watching"`. Nunca baja de `watched` a `watching` por un `PUT`.
- Guarda `positionSecs`, `durationSecs` y `updatedAt` actual; `200` → `WatchState`.

---

## PATCH `/api/media/{id}/watch-state`

Cambio explícito desde la UI.

```json
{ "status": "watched", "favorite": true }
```

Body objeto JSON; ambos campos son opcionales:

- `status` ∈ `none | watching | watched | dropped`; `favorite` booleano. Valores/tipos inválidos → `400`. Id inválido → `400`; media inexistente → `404`.
- `status: "none"` sin `favorite: true` → borra la fila de `watch_state` y devuelve el estado default (`positionSecs: 0`, `durationSecs: null`, `status: "none"`, `favorite: false`).
- `status: "none"` con `favorite: true` → reinicia `positionSecs` a `0` y `durationSecs` a `null`, mantiene `status: "none"` y `favorite: true`.
- `favorite: true` sin `status` conserva el `status`/progreso existentes o crea una fila si no había.
- Body vacío `{}` → no escribe y devuelve el estado actual o default.
- En los demás casos conserva posición/duración previas (o `0`/`null` si no había fila), aplica los campos enviados y hace upsert.
- `200` → `WatchState`.

---

## GET `/api/library`

Misma respuesta y parámetros que `GET /api/media`, pero fuerza `topLevel=true`: devuelve solo entidades de nivel superior (películas, series/colecciones, shorts y videos), nunca episodios. Acepta además `folder` y `excludeContainerIds` con las mismas reglas.

---

## GET `/api/library/containers`

Lista todos los contenedores (`is_container=1`), tanto raíz como anidados, para armar el árbol de contenedores en Ajustes. Cada ítem incluye `parentId` (`null` si es raíz). No aplica ningún filtro de exclusión: incluye también los contenedores ocultos (o con un ancestro oculto) para poder volver a mostrarlos.

```json
{
  "items": [
    { "id": 21, "title": "kiriko", "parentId": 20 },
    { "id": 12, "title": "Neo Genesis Evangelion", "parentId": null },
    { "id": 20, "title": "overwatch", "parentId": 10 },
    { "id": 10, "title": "short", "parentId": null },
    { "id": 22, "title": "tracer", "parentId": 20 }
  ]
}
```

Ordenado por `title COLLATE NOCASE`, luego `title` y `id` ascendentes; el frontend arma el árbol con `parentId` y ordena los hijos alfabéticamente.

---

## GET `/api/library/{id}`

Mismo payload `MediaDetail` y mismas reglas/errores que `GET /api/media/{id}`. No restringe a entidades de nivel superior.

---

## GET `/api/library/{id}/seasons`

Devuelve directamente el array `SeasonSummary[]` (vacío si el item no es contenedor o no tiene episodios). `400` id inválido; `404` media inexistente.

---

## GET `/api/shorts`

Feed paginado de videos cortos.

| Parámetro | Tipo | Default | Notas |
| --- | --- | --- | --- |
| `page` | number | `1` | ≥ 1. |
| `pageSize` | number | `10` | 1..30. |
| `seed` | string | — | Opcional; orden aleatorio estable. Vacío = sin seed. |
| `excludeContainerIds` | number | — | Repetible; excluye videos que pertenecen al subárbol de los contenedores indicados. |

Universo: `is_container=0`, `available=1`, `duration_secs IS NOT NULL`, `duration_secs < 480` y fuera del subárbol de los contenedores excluidos. No depende de `kind`.

- Sin `seed`: orden SQL `created_at DESC, id DESC` con `LIMIT/OFFSET`.
- Con `seed`: ordena de forma determinística todo el universo mediante un hash FNV-1a de `seed` combinado con el `id` (desempate por `id ASC`) y pagina en memoria.
- Respuesta `200` → `PaginatedMedia` con `MediaSummary[]` (mismo formato que `/api/media`).

---

## GET `/api/continue-watching`

Query: `limit` (default `20`, rango 1..50) y `excludeContainerIds` repetible. Valores inválidos → `400`.

Incluye media disponibles (`available=1`) con watch-state `status='watching'`, `duration_secs IS NOT NULL`, `0 < position_secs < duration_secs * 0.95`, excluyendo candidatos que pertenecen al subárbol de los contenedores indicados. Por cada contenedor que cumple eso agrega además como candidato su episodio hijo directo disponible más reciente en esas condiciones (`updated_at DESC, id DESC LIMIT 1`), también filtrado por `excludeContainerIds`. Luego ordena todos los candidatos por `updated_at DESC, id DESC`, deduplica por `id`, aplica `limit` y carga tags.

```json
{
  "items": [
    {
      "media": { /* MediaSummary */ },
      "positionSecs": 812.4,
      "durationSecs": 1440,
      "progressPct": 56.4,
      "updatedAt": "2026-12-14T17:40:00Z"
    }
  ]
}
```

`durationSecs` del item es la duración registrada en `watch_state` (0 si faltara).

---

## GET `/api/tags`

Query opcional:
- `favorite`: `true\|1` o `false\|0`; restringe el conteo a medios favoritos o no favoritos.
- `includeContainers`: `true\|1` (default) o `false\|0`; con `false` excluye contenedores.
- `onlyContainers`: `true\|1` o `false\|0` (default); con `true` cuenta solo contenedores.
- `excludeContainerIds`: repetible; solo cuenta asociaciones de media fuera del subárbol de los contenedores excluidos y omite tags que quedan sin conteo.

```json
{
  "items": [
    { "id": 2, "name": "drama", "count": 31 },
    { "id": 1, "name": "fantasy", "count": 18 }
  ]
}
```

Solo tags asociados a algún media visible y, si se indican `favorite`,
`includeContainers` u `onlyContainers`, a esos filtros; ordenado por
`count DESC`, `name` sin distinguir mayúsculas ascendente y `name` ascendente.

---

## POST `/api/import`

Ejecuta una importación completa escaneando `SCAN_ROOT`, sin body.

### Escaneo de `SCAN_ROOT`

- Recorre `SCAN_ROOT` recursivamente y crea un contenedor (`isContainer=true`) por cada subdirectorio, incluidos los anidados. Los archivos sueltos directamente en la raíz no se convierten en items.
- Ignora entradas ocultas (`.`), `@eaDir` y `#recycle`; sigue symlinks y evita ciclos por canonicalización.
- Cada contenedor y video usa su ruta absoluta canonical resultante como `path`; `title` es el último segmento o nombre sin extensión con `_` y `.` reemplazados por espacios; `tags` son todos los segmentos relativos con el mismo formateo; `parentPath` es el directorio padre si hay profundidad > 1.
- Genera un item de video por cada archivo con extensión `mp4`, `mkv`, `webm`, `mov`, `avi`, `m4v`, `ogv` o `ts` (sin distinguir mayúsculas) dentro de subdirectorios, ignorando nombres ocultos y sufijos `.part`, `.tmp` y `.!qb`. Los videos heredan los tags del contenedor, tienen `title` = nombre sin extensión con `_`/`.` → espacios y cuentan en `expanded`.
- Los metadatos opcionales (`description`, `ratingUrl`, `year`, `seasonNumber`, `episodeNumber`, `thumbnailPath`, `bannerPath`) quedan `null`.
- Si `SCAN_ROOT` no existe o no es un directorio → `500 internal` (el error queda en `lastError`).

### Preparación y persistencia

- Se inspecciona el filesystem de cada item (`available`, `sizeBytes`, `mtime`); si una ruta desaparece o tiene el tipo incorrecto entre el escaneo y la preparación se guarda con `available=false` y suma un warning. Para videos disponibles se reutiliza la duración previa si el `mtime` no cambió y había duración guardada; si no, se consulta con `ffprobe` (timeout 10 s) y si falla queda `durationSecs = null`.
- En una transacción SQLite se hace upsert por `path` ordenando padres antes que hijos: los existentes conservan `id`, `created_at` y `watch_state`; los nuevos usan `mtime`, si no el instante actual como `created_at`. Se reemplazan tags por item, la tabla `seasons` queda vacía y se eliminan las filas cuyo `path` ya no está en la importación (cascade a tags, temporadas, `watch_state` e hijos). **Nunca** se borran ni modifican archivos de medios.
- Cada corrida exitosa se registra en `import_runs` con `status='ok'`, `errors=0` y `message` = `"imported with N warning(s)"` si hubo warnings o `null`.
- Si falla la persistencia se responde `500 internal` y se intenta registrar una corrida `status='error'` (`errors=1`).
- Si hay una importación en curso (manual, arranque o watcher) → `409 conflict`.
- Si `CLEAR_THUMB_CACHE_ON_IMPORT=true`, tras una importación exitosa se vacía `THUMB_CACHE_DIR`.
- Cada importación exitosa emite un evento SSE en `/api/events`.

Respuesta `200`:

```json
{
  "runId": 7,
  "found": 320,
  "created": 12,
  "updated": 3,
  "removed": 1,
  "expanded": 180,
  "warnings": 2,
  "errors": 0,
  "durationMs": 1840,
  "message": "imported with 2 warning(s)"
}
```

`created` y `updated` cuentan altas y upserts de filas existentes por `path`; `removed` son filas eliminadas por no figurar en la importación; `expanded` son videos generados por el escaneo.

---

## GET `/api/import/status`

```json
{
  "running": false,
  "lastError": null,
  "lastRun": {
    "id": 7,
    "startedAt": "2026-12-15T18:00:00Z",
    "endedAt": "2026-12-15T18:00:01Z",
    "sourceHash": "…64 hex…",
    "found": 320,
    "created": 12,
    "updated": 3,
    "removed": 1,
    "expanded": 180,
    "warnings": 2,
    "errors": 0,
    "status": "ok",
    "message": "imported with 2 warning(s)"
  }
}
```

- `running`: hay una importación activa en memoria.
- `lastError`: último error de importación (lectura/validación/escaneo/persistencia) en memoria; se limpia cuando una importación posterior termina bien. No se persiste entre reinicios.
- `lastRun`: última fila de `import_runs` (`status` `ok` o `error`), o `null` si nunca se importó. `sourceHash` es el SHA-256 de las rutas generadas unidas por saltos de línea. Los timestamps se guardan como ISO 8601 UTC terminado en `Z`.

---

## GET `/api/events`

Stream SSE (`text/event-stream`) de importaciones terminadas. Solo las importaciones exitosas emiten evento; las fallidas no.

```
event: import-finished
id: 7
data: {"runId":7,"found":320,"created":12,"updated":3,"removed":1,"expanded":180,"warnings":2}
```

- Cada 15 s se envía un comentario keep-alive (`: keep-alive`) si no hay eventos.
- Los suscriptores reciben solo eventos futuros (sin replay); el canal interno tiene capacidad 64 y los mensajes desbordados se descartan.
- El cliente de la app (`useImportEvents`) se reconecta a los 3 s e invalida todas las queries al recibir un `data` con `runId` numérico.

---

## Operaciones que no existen

- No hay `PATCH`, `PUT` ni `DELETE` sobre `/api/media/{id}` ni `/api/library/{id}`: título, tags, jerarquía, artwork y disponibilidad se actualizan modificando la estructura de carpetas o los sidecars y reimportando; un item eliminado de la fuente se borra de SQLite (nunca del disco). El único estado escribible desde la API es `/api/media/{id}/watch-state`.
- No hay campo ni filtro `kind`, ni endpoint `/api/scan`, ni listado de carpetas por media.
- No hay autenticación; no exponer el puerto fuera de LAN/Tailscale.

---

## Resumen de errores y casos borde

| Caso | Respuesta |
| --- | --- |
| `id` de path no numérico | `400 bad_request` |
| `page < 1`, `pageSize` fuera de rango, bool/status/sort/order inválidos | `400 bad_request` |
| `GET /api/media/{id}` de fila `available=0` | `200` con `available: false` |
| Ruta inexistente | `404 not_found` (`route not found`) |
| Método no soportado | `405 method_not_allowed` |
| Stream de contenedor, no disponible o archivo ausente | `404 not_found`; `403` si falta permiso |
| Rango de bytes insatisfacible | `416` con `Content-Range: bytes */{size}` |
| `If-None-Match` coincidente en stream/imágenes | `304` sin body |
| Thumbnail/banner sin artwork, sidecar, video ni candidato | `404 not_found` |
| `ffmpeg` falla al generar thumbnail/banner | `503 service_unavailable` (falla cacheada) |
| `SCAN_ROOT` inexistente o no directorio | `500 internal`; queda `lastError` sin tocar SQLite |
| `POST /api/import` concurrente | `409 conflict` |
| Ruta desaparecida entre escaneo y preparación | Se importa `available: false` con warning |
| Archivo del volumen borrado tras importar | El media sigue visible con `available: true` hasta reimportar; stream/thumbnail responden `404`; al reimportar se elimina la fila (y sus hijos si era un directorio) |
| Health con base ausente o DB caída | `503` con `status: "degraded"` |
