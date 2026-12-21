# Backend JSON-first — plan de implementación

## 1. Objetivo

Reemplazar el escaneo del sistema de archivos por una importación declarativa desde un JSON. El JSON es la **fuente absoluta del catálogo**: define qué existe, su tipo, título, jerarquía, tags, artwork y orden. SQLite pasa a ser el catálogo de ejecución que consume la API; la app nunca lee el JSON directamente.

El backend mantiene el stack actual: Rust, Axum, SQLite, `sqlx`, streaming con `Range` y thumbnails con `ffmpeg`. No se agrega autenticación.

## 2. Decisiones cerradas

- El JSON es la única fuente de metadata. No hay inferencia por estructura de carpetas, nombre ni duración.
- La única lectura del filesystem además de validar existencia y `stat` es la expansión explícita de hijos: un contenedor puede pedir que se listen sus archivos de video. La expansión no decide tipos: el contenedor declara `kind` y los hijos lo heredan.
- No existe `POST /api/scan` ni módulo `scan`.
- La API lee siempre desde SQLite.
- La identidad lógica de un media es su `path` relativo a `MEDIA_ROOT`. El `id` numérico lo asigna la base y se mantiene entre importaciones mientras el `path` no cambie.
- Una importación completa hace upsert de todos los elementos del JSON y **elimina** las filas que ya no aparecen. Es un espejo del catálogo, no un escaneo incremental.
- El `watch_state` de los elementos que siguen existiendo se conserva porque el upsert mantiene el mismo `id`.
- La metadata de la biblioteca es de solo lectura desde la API. Se eliminan `PATCH /api/media/{id}` y `DELETE /api/media/{id}`; el estado de reproducción/favoritos sigue siendo editable.
- Los tags vienen del JSON y se reemplazan en cada importación.
- El artwork puede venir explícito en el JSON (`posterPath`, `bannerPath`); si falta, se mantiene el fallback actual por sidecars y primer episodio.
- El reset de datos es parte del corte: se borra la base vieja porque se reemplazan las migraciones por un esquema limpio. El usuario hace ese reset manualmente antes de desplegar.
- El borrado de la base implica perder `watch_state` existente. Si hay progreso que conservar, exportarlo antes del corte.

## 3. Contrato del JSON

Archivo configurado por `LIBRARY_JSON_PATH`; por defecto `/data/library.json`. En Docker ya está montado `./data:/data`, así que el archivo vive en `data/library.json` junto al `docker-compose.yml`.

```json
{
  "version": 1,
  "items": [
    {
      "path": "folders/overwatch/kiriko",
      "kind": "video",
      "title": "Kiriko",
      "isContainer": true,
      "expandChildren": "recursive",
      "tags": ["overwatch", "kiriko"],
      "posterPath": "folders/overwatch/kiriko/poster.jpg",
      "bannerPath": "folders/overwatch/kiriko/banner.jpg",
      "addedAt": "2026-12-15T10:00:00Z"
    },
    {
      "path": "Movies/Dune.2021.mkv",
      "kind": "movie",
      "title": "Dune",
      "year": 2021,
      "description": "Un duque, una especia y un imperio."
    },
    {
      "path": "Series/Frieren",
      "kind": "series",
      "title": "Frieren",
      "isContainer": true,
      "year": 2023,
      "tags": ["fantasy"],
      "posterPath": "Series/Frieren/poster.jpg"
    },
    {
      "path": "Series/Frieren/Season 1/Frieren.S01E01.mkv",
      "parentPath": "Series/Frieren",
      "kind": "series",
      "title": "El viaje",
      "seasonNumber": 1,
      "episodeNumber": 1,
      "durationSecs": 1440
    },
    {
      "path": "shorts/suelto.mp4",
      "kind": "short",
      "title": "Suelto"
    }
  ]
}
```

`expandChildren` no crea contenedores nuevos: enumera archivos de video dentro del contenedor declarado y los cuelga de él. Si una subcarpeta también está declarada como contenedor en el JSON, la expansión recursiva no entra en esa subcarpeta; esa colección maneja sus propios hijos.

Los hijos expandidos:
- heredan `kind` del contenedor (`short` o `video`);
- heredan las tags del contenedor;
- usan como título el nombre del archivo sin extensión, con `_` y `.` convertidos en espacios y `trim()` al final;
- no tienen `seasonNumber`, `episodeNumber`, `year`, `durationSecs`, `description`, `ratingUrl`, `nsfw` ni artwork;
- usan sidecar o thumbnail generado;
- quedan ordenados por `path`;
- no admiten `durationSecs` inferida por el backend.

Un archivo declarado explícitamente nunca se duplica: si la expansión encuentra un `path` que ya está en el JSON, se descarta el hijo generado.

Solo se permite `expandChildren` en contenedores con `kind: "short"` o `kind: "video"`. Para series y películas se listan los archivos explícitamente.

### Campos

| Campo | Obligatorio | Reglas |
| --- | --- | --- |
| `version` | Sí | Debe ser `1`. |
| `items` | Sí | Array; puede estar vacío para dejar la biblioteca vacía. |
| `path` | Sí | Relativo a `MEDIA_ROOT`; separadores `/`; sin `..`, sin ruta absoluta, sin `.`; único. |
| `kind` | Sí | `movie`, `series`, `short` o `video`. |
| `title` | Sí | Texto no vacío después de `trim()`. |
| `isContainer` | No | Default `false`. Los contenedores son carpetas; los archivos deben ser `false`. |
| `expandChildren` | No | Solo contenedores `short`/`video`: `"direct"` lista solo archivos directos; `"recursive"` recorre subcarpetas salvo contenedores explícitos. |
| `parentPath` | No | Debe referenciar otro item del JSON con `isContainer: true`; `null`/ausente para nivel superior. |
| `seasonNumber` | No | Entero ≥ 0; `0` = especiales. |
| `episodeNumber` | No | Entero ≥ 0. |
| `year` | No | Entero razonable (1800–2100). |
| `durationSecs` | No | Número ≥ 0. El backend no ejecuta `ffprobe` para completarlo. |
| `description` | No | Texto libre. |
| `ratingUrl` | No | `http://` o `https://`. |
| `nsfw` | No | Boolean; default `false`. |
| `tags` | No | Array de strings; se normalizan y deduplican sin distinguir mayúsculas. |
| `posterPath` | No | Imagen relativa a `MEDIA_ROOT`; se usa para `/thumbnail`. |
| `bannerPath` | No | Imagen relativa a `MEDIA_ROOT`; se usa para `/banner`. |
| `addedAt` | No | ISO 8601 UTC. Si falta, se usa `mtime` o `now` para ordenar “últimos agregados”. |

### Validaciones que deben fallar con `400`

- JSON inválido o `version` distinta de `1`.
- `path` duplicado, absoluto, con `..`, vacío o fuera de `MEDIA_ROOT`.
- `kind` desconocido.
- `parentPath` inexistente, apuntando a un archivo no contenedor, a sí mismo o generando un ciclo.
- `expandChildren` en un item que no es contenedor, o en un contenedor que no sea `short`/`video`.
- `expandChildren` con un valor distinto de `"direct"` o `"recursive"`.
- Tags/artwork con tipos incorrectos.
- `ratingUrl` que no sea `http(s)`.
- `seasonNumber` o `episodeNumber` negativos.

Una ruta declarada que no existe en disco **no invalida la importación completa**: se importa con `available=0` y se devuelve como warning. Un JSON inválido no modifica la base.

## 4. Esquema limpio

Reemplazar las migraciones actuales por una base limpia. El corte requiere borrar la base anterior.

```sql
CREATE TABLE media (
  id             INTEGER PRIMARY KEY,
  path           TEXT NOT NULL UNIQUE,
  kind           TEXT NOT NULL CHECK (kind IN ('movie','series','short','video')),
  title          TEXT NOT NULL,
  description    TEXT,
  nsfw           INTEGER NOT NULL DEFAULT 0,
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
```

Mantener `tags`, `media_tags`, `watch_state` y `seasons` con la misma forma que hoy. Eliminar `kind_source`, `media_tags.source` y `scan_runs`; agregar `import_runs`:

```sql
CREATE TABLE import_runs (
  id         INTEGER PRIMARY KEY,
  started_at TEXT NOT NULL,
  ended_at   TEXT,
  json_hash  TEXT,
  found      INTEGER NOT NULL DEFAULT 0,
  created    INTEGER NOT NULL DEFAULT 0,
  updated    INTEGER NOT NULL DEFAULT 0,
  removed    INTEGER NOT NULL DEFAULT 0,
  expanded   INTEGER NOT NULL DEFAULT 0,
  warnings   INTEGER NOT NULL DEFAULT 0,
  errors     INTEGER NOT NULL DEFAULT 0,
  status     TEXT NOT NULL DEFAULT 'running'
             CHECK (status IN ('running','ok','error')),
  message    TEXT
);
```

`thumbnail_path` y `banner_path` guardan las rutas de artwork relativas a `MEDIA_ROOT`.

## 5. Algoritmo de importación

1. Leer el archivo de `LIBRARY_JSON_PATH`.
2. Parsear y validar todo el documento en memoria.
3. Expandir hijos de los contenedores con `expandChildren`:
   - `direct`: solo archivos de video directos dentro de la carpeta del contenedor;
   - `recursive`: todos los archivos de video descendientes, sin entrar en subcarpetas que sean contenedores explícitos del JSON;
   - ignorar ocultos, `@eaDir`, `#recycle`, `.part`, `.tmp` y `.!qb`;
   - extensiones: `mp4`, `mkv`, `webm`, `mov`, `avi`, `m4v`, `ogv`, `ts`;
   - si un archivo ya está declarado explícitamente, gana la entrada explícita;
   - si la carpeta del contenedor no existe o no es un directorio, no se agrega un warning extra: ya lo reporta la validación de existencia del contenedor;
   - si la carpeta existe pero una subcarpeta no se puede leer, se agrega **un** warning por contenedor y la importación continúa;
   - `expanded` cuenta solo los hijos generados que terminan persistidos.
4. Calcular un hash SHA-256 del contenido para `import_runs.json_hash`.
5. Abrir una transacción.
6. Resolver padres por `path` y ordenar por profundidad para insertar contenedores antes que hijos.
7. Upsert de cada item por `path`:
   - preservar `id` y `created_at` si ya existe;
   - actualizar título, tipo, descripción, NSFW, año, temporadas/episodios, artwork y jerarquía;
   - recalcular `size_bytes` y `mtime` con `stat`;
   - `available=1` si la ruta existe y está dentro de `MEDIA_ROOT`, si no `0` + warning;
   - para nuevos, usar `addedAt` o fecha de archivo para `created_at`.
8. Reemplazar tags: borrar los vínculos del media e insertar los del JSON. Los hijos expandidos heredan las tags del contenedor.
9. Recrear/actualizar `seasons` para los hijos con `seasonNumber`.
10. Borrar las filas de `media` cuyo `path` no está en el JSON ni entre los hijos expandidos. El `ON DELETE CASCADE` limpia tags, temporadas y estado.
11. Borrar la caché de thumbnails si `CLEAR_THUMB_CACHE_ON_IMPORT=true` (default `true`).
12. Registrar el resultado en `import_runs` y hacer commit.
13. Devolver `ImportResult` con `found`, `created`, `updated`, `removed`, `expanded`, `warnings`, `errors`, `message`.

La importación es la única operación que escribe catálogo. Un guard de proceso debe impedir importaciones concurrentes y devolver `409 conflict`.

## 6. Configuración

Agregar a `Config`:

| Variable | Default | Uso |
| --- | --- | --- |
| `LIBRARY_JSON_PATH` | `/data/library.json` | JSON fuente. |
| `IMPORT_ON_STARTUP` | `true` | Importar al arrancar si el archivo existe. |
| `CLEAR_THUMB_CACHE_ON_IMPORT` | `true` | Limpiar caché generada tras importar. |

Si `IMPORT_ON_STARTUP=true` y el archivo no existe, el backend debe arrancar con la biblioteca vacía y dejar un warning en logs. Si el archivo existe y es inválido, arrancar en modo degradado con error visible en `/api/import/status` sin tumbar el proceso.

## 7. API resultante

### Nuevos

- `POST /api/import` — ejecuta la importación desde `LIBRARY_JSON_PATH`; `200` con `ImportResult`.
- `GET /api/import/status` — última corrida y estado.
- `POST /api/import` concurrente → `409 conflict`.

### Se eliminan

- `POST /api/scan`.
- `GET /api/scan/status`.
- `PATCH /api/media/{id}` (metadata).
- `DELETE /api/media/{id}` (metadata).

### Se mantienen

- `GET /api/media`, `GET /api/media/{id}`.
- `GET /api/library`, `GET /api/library/folders`, `GET /api/library/{id}`,
  `GET /api/library/{id}/seasons`.
- `GET /api/tags`.
- `GET /api/shorts`.
- `GET /api/continue-watching`.
- `PUT/PATCH /api/media/{id}/watch-state`.
- `GET /api/media/{id}/stream`.
- `GET /api/media/{id}/thumbnail` y `/banner`.
- `GET /api/health`.

## 8. Thumbnails y artwork

- Si `thumbnail_path`/`banner_path` están definidos, servir esa imagen directamente con ETag y `Cache-Control`, validando que esté dentro de `MEDIA_ROOT`.
- Si no, mantener el fallback actual:
  1. sidecar `poster.*`/`cover.*`/`folder.*` o `banner.*`/`backdrop.*`;
  2. para contenedores, artwork del primer episodio;
  3. generación con `ffmpeg` y caché en disco.
- El import debe limpiar la caché de thumbnails para evitar que una relación vieja deje imágenes asociadas a otro media.
- La app puede seguir cacheando por URL; después de un import conviene recargar/limpiar caché del cliente.

## 9. Tests mínimos

- Parser y validación:
  - JSON válido mínimo;
  - versión incorrecta;
  - path duplicado;
  - path absoluto/`..`;
  - padre inexistente o no contenedor;
  - ciclo de padres;
  - URL inválida.
- Importación:
  - crea películas, series, colecciones, shorts y videos;
  - `expandChildren: "direct"` crea solo hijos directos;
  - `expandChildren: "recursive"` incluye subcarpetas y respeta contenedores explícitos;
  - hijos expandidos heredan kind y tags del contenedor;
  - entrada explícita gana sobre archivo expandido;
  - archivos ocultos, temporales y carpetas ignoradas no se expanden;
  - asignar `parent_id`, temporadas y episodios;
  - tags exactos;
  - artwork explícito;
  - archivo faltante → `available=0` + warning;
  - segunda importación conserva IDs y `watch_state`;
  - eliminar un item del JSON borra su fila y su estado;
  - `items: []` vacía la biblioteca;
  - JSON inválido no modifica la base;
  - import concurrente → `409`.
- API:
  - `/api/import` y `/api/import/status`;
  - endpoints eliminados devuelven 404/405;
  - biblioteca, detalle, shorts, tags, continue-watching y streaming siguen funcionando.
- Regresión:
  - `cargo fmt --check`
  - `cargo clippy --all-targets -- -D warnings`
  - `cargo test`

## 10. Corte y despliegue

El nuevo esquema no es compatible con la base anterior. Antes de levantar la versión nueva:

```bash
cd /srv/app/self-hosting-media
docker compose down
rm -f data/library.db data/library.db-wal data/library.db-shm
rm -rf data/thumbnails
# colocar el library.json en data/library.json
docker compose up -d --build
```

Verificar:

```bash
curl -sS http://192.168.1.71:8081/api/health
curl -sS -X POST http://192.168.1.71:8081/api/import
curl -sS http://192.168.1.71:8081/api/import/status
curl -sS 'http://192.168.1.71:8081/api/library?pageSize=5&nsfw=include'
```

## 11. Fuera de alcance de esta fase

- Cambios de UI. La app todavía tiene botones de escaneo que se actualizarán en una fase siguiente para llamar a `/api/import`.
- Sin `ffprobe` en el backend: duración y clasificación las define el JSON. La expansión de hijos no calcula duración.
- Edición manual de metadata desde la app.
- Expansión automática de subcarpetas como contenedores: cada colección hija se declara explícitamente en el JSON.
- Escritura sobre `MEDIA_ROOT`: sigue siendo read-only.
