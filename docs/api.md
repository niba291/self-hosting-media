# API Contract

Base URL: `http://192.168.1.71:8081/api` (Docker Compose publishes `${API_PORT:-8081}` on the host and the container listens on port `8080`; in local development `BIND_ADDR` defaults to `0.0.0.0:8080`).

- JSON is served as `application/json`, except streaming (`video/*`), images (`image/*`) and SSE events (`text/event-stream`).
- No authentication or users: designed for a trusted LAN/Tailscale network. CORS is permissive.
- JSON fields use `camelCase`; SQL columns use `snake_case`.
- Unknown query parameters are ignored on list endpoints; invalid values for known parameters return `400 bad_request`.
- Errors have a stable shape:

```json
{ "error": "not_found", "message": "media 42 not found" }
```

Error codes and HTTP statuses:

| `error` | HTTP | When |
| --- | --- | --- |
| `bad_request` | 400 | Invalid id, query, JSON or request body. |
| `forbidden` | 403 | Missing permission when resolving or opening a media file. |
| `not_found` | 404 | Unknown route, media, file or thumbnail. |
| `method_not_allowed` | 405 | Unsupported HTTP method on a known route. |
| `conflict` | 409 | An import is already running. |
| `service_unavailable` | 503 | `ffmpeg` generation failure (cached) or degraded health. |
| `internal` | 500 | Internal error; the public `message` is always `"internal server error"`. |

Unknown routes return `404` with `{ "error": "not_found", "message": "route not found" }`. Known routes with the wrong method return `405` with `{ "error": "method_not_allowed", "message": "method not allowed" }`.

---

## Base types

There is no `kind` field or type filter: shorts are derived from duration and series/collections from `isContainer`.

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
  favorite: boolean;
}

interface SeasonSummary {
  seasonNumber: number;
  title: string | null;
  episodes: MediaSummary[];
}

interface MediaDetail extends MediaSummary {
  path: string;
  ratingUrl: string | null;
  bannerUrl: string | null;      // /api/media/{id}/banner without a version query
  sizeBytes: number | null;
  watchState: WatchState;
  episodes: MediaSummary[];      // direct children
  seasons: SeasonSummary[];      // empty if the item is not a container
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

`MediaSummary` aggregation notes:

- `thumbnailUrl`/`posterUrl` and `backdropUrl` are versioned with `mtime` and `sizeBytes` (`0` when missing).
- On containers, `available` is `true` if it has at least one available direct child (or its own `available` when it has no children). `progressPct` uses the container's own progress when it has a recorded playback duration; otherwise it is the average progress of its direct children. `watchStatus` uses the container's own status when it is not `none`; otherwise: `watching` if any child is `watching`, `watched` if all children are `watched`, `watching` if any child is `watched`, and `none` otherwise.
- `progressPct` is computed from `watch_state.duration_secs` (not the file duration) and rounded to one decimal place; it is `0` when no progress has been recorded.
- `favorite` is derived from `watch_state.favorite` (`false` when there is no watch state).
- `tags` are ordered case-insensitively by name.

---

## GET `/` (root, outside `/api`)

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

- `200` when SQLite responds and `SCAN_ROOT` exists and is a directory; otherwise `503` with `status: "degraded"` and `database: "ok" | "error"`.
- `mediaRoot` reports the configured value of `SCAN_ROOT`.

---

## GET `/api/media`

Paginated list with filters.

| Parameter | Type | Default | Notes |
| --- | --- | --- | --- |
| `tag` | string | — | Repeatable; requires all tags (AND, case-insensitive). Deduplicated. |
| `q` | string | — | Searches `title` and `description` with case-insensitive `LIKE`; `%` and `_` are treated literally. |
| `status` | `none\|watching\|watched\|dropped` | — | Filters by `watch_state.status`. |
| `favorite` | `true\|false\|1\|0` | — | Filters by favorite (missing = `false`). |
| `parentId` | number | — | Direct children of the given container. |
| `includeContainers` | bool | `true` | `false` hides containers. |
| `onlyContainers` | bool | `false` | `true` shows only containers. |
| `topLevel` | bool | `false` | `true` filters `parent_id IS NULL`. |
| `folder` | string | — | `__root__` (paths without `/`), `folders` (direct children under `folders/`), or an exact `folder` / `folder/...` prefix. |
| `excludeContainerIds` | number | — | Repeatable; excludes the given containers and all their descendants (subtree via `parent_id`). Sibling containers remain visible. |
| `sort` | `title\|added\|year\|lastWatched\|favorited` | `added` | See sorting rules below. |
| `order` | `asc\|desc` | `desc` | |
| `page` | number | `1` | Must be ≥ 1. |
| `pageSize` | number | `40` | Between 1 and 100. |

Sorting:

- `added`: `created_at`, then `id` (in the requested direction).
- `title`: `title COLLATE NOCASE`, then `id`.
- `year`: nulls last (`year IS NULL ASC`), then `year` and `id`.
- `lastWatched`: items without watch state last (`ws.updated_at IS NULL ASC`), then `ws.updated_at` and `id`.
- `favorited`: most recently favorited first according to `ws.favorited_at` (set when added to favorites and preserved while it remains a favorite); falls back to `ws.updated_at` for existing favorites without a timestamp, with non-favorites last. Then `id`.

Response `200`:

```json
{
  "items": [ /* MediaSummary[] */ ],
  "total": 132,
  "page": 1,
  "pageSize": 40,
  "hasMore": true
}
```

Media with `available=false` still appear in lists (indicated by the `available` field).

---

## GET `/api/media/{id}`

`200` → `MediaDetail` for any existing row, even when `available=false` (there is no `includeMissing` parameter). The id does not have to be a top-level entity.

- `404` if the id does not exist in SQLite; `400` if it is not numeric.
- `episodes`: direct children (`parent_id = id`) ordered by `COALESCE(seasonNumber, 1)`, numbered episodes before unnumbered ones and, among unnumbered ones, by `created_at DESC`; then `episodeNumber` and `id` ascending.
- `seasons`: only when the item is a container; groups `episodes` by `seasonNumber ?? 1`, with season `0` (specials) last. Each season's `title` comes from the `seasons` table and is currently returned as `null`.
- `watchState`: the `watch_state` row or the default state (`positionSecs: 0`, `durationSecs: null`, `status: "none"`, `favorite: false`, `updatedAt` = the media's `updated_at`).

---

## PATCH `/api/media/{id}` (and `/api/library/{id}`)

Edits the description and adds manual tags to any media item (container/collection or video).

```json
{ "description": "Collection synopsis", "tags": ["kiriko", "widow"] }
```

- Request body must be a JSON object; both fields are optional and any other field → `400`. `description` is a string (trimmed; empty string or `null` clears it); `tags` is an array of non-empty strings that are **added** without duplicates (case-insensitive comparison; repeated whitespace is collapsed). Invalid types/values → `400`. Invalid id → `400`; missing media → `404`.
- `{}` changes nothing and returns the current state.
- Added tags are marked as manual (`media_tags.source = 'manual'`). Reimports replace only scan tags (`source = 'scan'`) and preserve the description and manual tags. If a scan tag is added manually, it becomes manual and survives reimport.
- `title`, `path`, `parentId`, `isContainer`, artwork and hierarchy cannot be edited through this endpoint. `DELETE` and `PUT` on media still do not exist (`405`).

Response `200`:

```json
{
  "id": 12,
  "description": "Collection synopsis",
  "tags": ["kiriko", "overwatch", "widow"]
}
```

The returned `tags` array contains all tags for the media item, sorted case-insensitively by name.

---

## GET/HEAD `/api/media/{id}/stream`

Serves the video file with `Range` support.

- Requires an existing row, `is_container=0`, `available=1`, and an existing/resolvable regular file.
- Errors: `400` invalid id; `404` missing row, container, unavailable media, missing file or path that is not a file; `403` permission denied; `500` internal error while resolving/opening.
- Without `Range` (or with a multiple range, a unit other than `bytes`, or an invalid format) → full `200`.
- With a valid range (`bytes=start-end`, `bytes=start-`, `bytes=-suffix`) → `206` with `Content-Range: bytes start-end/size`. `end` is clamped to the last byte; if `end < start`, the full file is served (`200`).
- Unsatisfiable range (`start >= size`, suffix `0` or empty file) → `416` with `Content-Range: bytes */{size}`.
- `If-None-Match` matching the ETag → `304` (accepts lists, `W/` prefix and `*`).
- `If-Range`: `Range` is honored only when it matches the current ETag; otherwise the full file is served with `200`.
- `HEAD` returns the same headers without a body.

Headers:

```
Accept-Ranges: bytes
Content-Type: video/mp4 | video/x-matroska | video/webm | video/quicktime |
              video/x-msvideo | video/x-m4v | video/ogg | video/mp2t
ETag: "<sha256 of path|mtime_nanos|size>"
Cache-Control: private, max-age=86400
Content-Disposition: inline; filename*=UTF-8''<encoded name>
Content-Length: <bytes>            (200 and 206)
Content-Range: bytes a-b/total     (206 and 416)
```

Extensions that do not map to a known video type use `application/octet-stream`.

---

## GET `/api/media/{id}/thumbnail` and `/banner`

- `GET /api/media/{id}/thumbnail?w=320`: `w` is optional and between 64 and 1024 (default `THUMB_WIDTH`, normally 320); invalid → `400 bad_request`. It is part of the generated thumbnail cache key.
- `GET /api/media/{id}/banner`: ignores `w`; generated images are 1280×720 (16:9 crop).

Resolution for a non-container item:

1. **Explicit artwork** from the catalog's `thumbnailPath`/`bannerPath`, resolved as `base.join(path)` (absolute paths are used as-is). It must exist, be a file and be non-empty; otherwise it is ignored and fallback continues.
2. **Sidecar** in the file's directory: for thumbnails `poster.*`, `cover.*`, `folder.*`; for banners `banner.*`, `backdrop.*` (`jpg`, `jpeg`, `png`, `webp`). The first existing non-empty file is used.
3. If there is no sidecar and the extension is a video, a frame is generated with `ffmpeg` and cached in `THUMB_CACHE_DIR`.

For containers:

1. The container's own explicit artwork.
2. Sidecar in the container's directory (`canonicalize(base.join(path))`).
3. Up to 4 available direct non-container children (specials last, ordered by season/episode), then up to 8 available non-container descendants, in that order. For each candidate the file is resolved (on failure the next one is tried) and its sidecar or, for a video, its generated frame is served. The first one that resolves is returned; if none do, `404`.

Image headers (also sent on `304` except `Content-Length`):

```
Content-Type: image/jpeg | image/png | image/webp | image/gif
Cache-Control: public, max-age=300, must-revalidate
ETag: "<sha256>"
X-Content-Type-Options: nosniff
Content-Length: <bytes>    (only 200)
```

- `Content-Type` comes from the extension for explicit artwork/sidecars; generated images are `image/jpeg`.
- ETag for explicit artwork/sidecars: hash of `canonical_path|mtime_nanos|size`; ETag for generated images: hash of `path|mtime_secs|mtime_nanos|size|width|variant`.
- Matching `If-None-Match` (lists, `W/`, `*`) → `304`.
- Errors: `400` invalid id or `w`; `404` missing media, `available=0`, item with no video/sidecar or no candidate for a container; `500` internal error; `503 service_unavailable` if `ffmpeg` fails.
- Generation failures are cached on disk: 5 minutes (`300 s`) for deterministic failures (process fails or produces no output) and 60 seconds for timeouts/transient failures. The cache is pruned by age (FIFO, excluding files from the last 60 s) down to `THUMB_CACHE_MB`; each key uses single-flight and a `THUMB_CONCURRENCY` semaphore.

---

## PUT `/api/media/{id}/watch-state`

Periodic report from the player.

```json
{ "positionSecs": 812.4, "durationSecs": 1440 }
```

- Requires a JSON object with finite numeric `positionSecs` and `durationSecs`; `positionSecs >= 0`, `durationSecs > 0`. Otherwise → `400`. Invalid id → `400`; missing media → `404`.
- If `positionSecs < 5`: writes nothing and returns the existing `WatchState` or the default one (avoids marking as "watching" when opening a video).
- Otherwise: preserves only `favorite` from the previous state and derives `status = "watched"` when `positionSecs >= 0.95 * durationSecs` or the previous status was already `watched`; otherwise `"watching"`. A `PUT` never downgrades `watched` to `watching`.
- Stores `positionSecs`, `durationSecs` and the current `updatedAt`; `200` → `WatchState`.

---

## PATCH `/api/media/{id}/watch-state`

Explicit change from the UI.

```json
{ "status": "watched", "favorite": true }
```

Body must be a JSON object; both fields are optional:

- `status` ∈ `none | watching | watched | dropped`; `favorite` boolean. Invalid values/types → `400`. Invalid id → `400`; missing media → `404`.
- `status: "none"` without `favorite: true` → deletes the `watch_state` row and returns the default state (`positionSecs: 0`, `durationSecs: null`, `status: "none"`, `favorite: false`).
- `status: "none"` with `favorite: true` → resets `positionSecs` to `0` and `durationSecs` to `null`, keeping `status: "none"` and `favorite: true`.
- `favorite: true` without `status` preserves the existing `status`/progress or creates a row if there was none. `favorited_at` is recorded when added to favorites, preserved while it remains a favorite and cleared when removed.
- Empty body `{}` → writes nothing and returns the current or default state.
- In all other cases it preserves the previous position/duration (or `0`/`null` if there was no row), applies the sent fields and upserts.
- `200` → `WatchState`.

---

## GET `/api/library`

Same response and parameters as `GET /api/media`, but forces `topLevel=true`: returns only top-level entities (movies, series/collections, shorts and videos), never episodes. It also accepts `folder` and `excludeContainerIds` with the same rules.

---

## GET `/api/library/containers`

Lists all containers (`is_container=1`), both root and nested, to build the container tree in Settings. Each item includes `parentId` (`null` if root). No exclusion filter is applied: hidden containers (or containers with a hidden ancestor) are included so they can be shown again.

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

Ordered by `title COLLATE NOCASE`, then `title` and `id` ascending; the frontend builds the tree using `parentId` and sorts children alphabetically.

---

## GET `/api/library/{id}`

Same `MediaDetail` payload and the same rules/errors as `GET /api/media/{id}`. Not restricted to top-level entities.

---

## GET `/api/library/{id}/seasons`

Returns the `SeasonSummary[]` array directly (empty if the item is not a container or has no episodes). `400` invalid id; `404` missing media.

---

## GET `/api/shorts`

Paginated feed of short videos.

| Parameter | Type | Default | Notes |
| --- | --- | --- | --- |
| `page` | number | `1` | ≥ 1. |
| `pageSize` | number | `10` | 1..30. |
| `seed` | string | — | Optional; stable random order. Empty = no seed. |
| `excludeContainerIds` | number | — | Repeatable; excludes videos that belong to the subtree of the given containers. |

Universe: `is_container=0`, `available=1`, `duration_secs IS NOT NULL`, `duration_secs < 480` and outside the subtree of excluded containers. Does not depend on `kind`.

- Without `seed`: SQL order `created_at DESC, id DESC` with `LIMIT/OFFSET`.
- With `seed`: deterministically sorts the whole universe using an FNV-1a hash of `seed` combined with the `id` (tie-break by `id ASC`) and paginates in memory.
- Response `200` → `PaginatedMedia` with `MediaSummary[]` (same format as `/api/media`).

---

## GET `/api/continue-watching`

Query: `limit` (default `20`, range 1..50) and repeatable `excludeContainerIds`. Invalid values → `400`.

Includes available media (`available=1`) with watch state `status='watching'`, `duration_secs IS NOT NULL`, `0 < position_secs < duration_secs * 0.95`, excluding candidates that belong to the subtree of the given containers. For each container matching those conditions, its most recent available direct child episode in progress is also added as a candidate (`updated_at DESC, id DESC LIMIT 1`), also filtered by `excludeContainerIds`. All candidates are then ordered by `updated_at DESC, id DESC`, deduplicated by `id`, limited and loaded with tags.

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

The item's `durationSecs` is the duration recorded in `watch_state` (`0` if missing).

---

## GET `/api/tags`

Optional query:
- `favorite`: `true\|1` or `false\|0`; restricts counting to favorite or non-favorite media.
- `includeContainers`: `true\|1` (default) or `false\|0`; `false` excludes containers.
- `onlyContainers`: `true\|1` or `false\|0` (default); `true` counts only containers.
- `excludeContainerIds`: repeatable; only counts media associations outside the subtree of excluded containers and omits tags left with no count.

```json
{
  "items": [
    { "id": 2, "name": "drama", "count": 31 },
    { "id": 1, "name": "fantasy", "count": 18 }
  ]
}
```

Only tags associated with some visible media and, when `favorite`, `includeContainers` or `onlyContainers` are given, matching those filters; ordered by `count DESC`, case-insensitive `name` ascending and then `name` ascending.

---

## POST `/api/import`

Runs a full import by scanning `SCAN_ROOT`, with no body.

### Scanning `SCAN_ROOT`

- Recursively walks `SCAN_ROOT` and creates a container (`isContainer=true`) for each subdirectory, including nested ones. Loose files directly in the root are not turned into items.
- Ignores hidden entries (`.`), `@eaDir` and `#recycle`; follows symlinks and avoids cycles via canonicalization.
- Each container and video uses its resulting canonical absolute path as `path`; `title` is the last segment or filename without extension with `_` and `.` replaced by spaces; `tags` are all relative path segments with the same formatting; `parentPath` is the parent directory when depth > 1.
- Generates one video item for each file with extension `mp4`, `mkv`, `webm`, `mov`, `avi`, `m4v`, `ogv` or `ts` (case-insensitive) inside subdirectories, ignoring hidden names and suffixes `.part`, `.tmp` and `.!qb`. Videos inherit the container's tags, have `title` = filename without extension with `_`/`.` → spaces, and count toward `expanded`.
- Optional metadata (`description`, `ratingUrl`, `year`, `seasonNumber`, `episodeNumber`, `thumbnailPath`, `bannerPath`) starts as `null` for new items.
- If `SCAN_ROOT` does not exist or is not a directory → `500 internal` (the error is stored in `lastError`).

### Preparation and persistence

- Each item's filesystem is inspected (`available`, `sizeBytes`, `mtime`); if a path disappears or has the wrong type between scanning and preparation, it is saved with `available=false` and increments a warning. For available videos, the previous duration is reused when `mtime` did not change and a duration was stored; otherwise `ffprobe` is queried (10 s timeout) and if it fails `durationSecs = null`.
- In a SQLite transaction, rows are upserted by `path` with parents before children: existing rows preserve `id`, `created_at`, `description`, `watch_state` and manual tags (`media_tags.source = 'manual'`); new rows use `mtime`, or the current time when missing, as `created_at`. Only scan tags (`source = 'scan'`) are replaced per item, the `seasons` table is cleared, and rows whose `path` is no longer part of the import are deleted (cascade to tags, seasons, `watch_state` and children). Media files are **never** deleted or modified.
- Each successful run is recorded in `import_runs` with `status='ok'`, `errors=0` and `message` = `"imported with N warning(s)"` when there were warnings, otherwise `null`.
- If persistence fails, the response is `500 internal` and an attempt is made to record a run with `status='error'` (`errors=1`).
- If an import is already running (manual, startup or watcher) → `409 conflict`.
- If `CLEAR_THUMB_CACHE_ON_IMPORT=true`, `THUMB_CACHE_DIR` is emptied after a successful import.
- Each successful import emits an SSE event on `/api/events`.

Response `200`:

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

`created` and `updated` count inserts and updates of existing rows by `path`; `removed` counts rows deleted because they no longer appear in the import; `expanded` counts videos generated by the scan.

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

- `running`: an import is currently active in memory.
- `lastError`: last import error (read/validation/scan/persistence) in memory; cleared when a later import succeeds. Not persisted across restarts.
- `lastRun`: latest row from `import_runs` (`status` `ok` or `error`), or `null` if no import has ever run. `sourceHash` is the SHA-256 of the generated paths joined by newlines. Timestamps are stored as ISO 8601 UTC ending in `Z`.

---

## GET `/api/events`

SSE stream (`text/event-stream`) of finished imports. Only successful imports emit an event; failed imports do not.

```
event: import-finished
id: 7
data: {"runId":7,"found":320,"created":12,"updated":3,"removed":1,"expanded":180,"warnings":2}
```

- A keep-alive comment (`: keep-alive`) is sent every 15 s when there are no events.
- Subscribers receive only future events (no replay); the internal channel has capacity 64 and overflowed messages are dropped.
- The app client (`useImportEvents`) reconnects after 3 s and invalidates all queries when it receives a `data` line with a numeric `runId`.

---

## Operations that do not exist

- There is no `PUT` or `DELETE` on `/api/media/{id}` or `/api/library/{id}`: title, hierarchy, artwork and availability are updated by changing the folder structure or sidecars and reimporting; an item removed from the source is deleted from SQLite (never from disk). The only writable state from the API is `watch-state` and, via `PATCH`, `description` and manual tags.
- There is no endpoint to remove manual tags (they can simply stop being used in the UI; scan tags are recalculated on reimport).
- There is no `kind` field or filter, no `/api/scan` endpoint and no per-media folder listing.
- There is no authentication; do not expose the port outside LAN/Tailscale.

---

## Error and edge-case summary

| Case | Response |
| --- | --- |
| Non-numeric path `id` | `400 bad_request` |
| `page < 1`, `pageSize` out of range, invalid bool/status/sort/order | `400 bad_request` |
| `GET /api/media/{id}` on a row with `available=0` | `200` with `available: false` |
| Unknown route | `404 not_found` (`route not found`) |
| Unsupported method | `405 method_not_allowed` |
| Stream of a container, unavailable item or missing file | `404 not_found`; `403` if permission is missing |
| Unsatisfiable byte range | `416` with `Content-Range: bytes */{size}` |
| Matching `If-None-Match` on stream/images | `304` without body |
| Thumbnail/banner with no artwork, sidecar, video or candidate | `404 not_found` |
| `ffmpeg` fails generating thumbnail/banner | `503 service_unavailable` (failure cached) |
| `PATCH /api/media/{id}` with unknown fields or invalid types | `400 bad_request` |
| `PATCH /api/media/{id}` for a missing id | `404 not_found` |
| `SCAN_ROOT` missing or not a directory | `500 internal`; stored in `lastError` without touching SQLite |
| Concurrent `POST /api/import` | `409 conflict` |
| Path disappears between scan and preparation | Imported with `available: false` and a warning |
| File deleted from the volume after import | Media remains visible with `available: true` until reimport; stream/thumbnail return `404`; reimport deletes the row (and its children if it was a directory) |
| Health with missing base or DB down | `503` with `status: "degraded"` |
