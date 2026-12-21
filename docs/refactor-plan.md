# Plan de revisión y refactor

## 1. Backend (Rust/Axum)

### 1.1 Unificar la capa de consultas de media (alta prioridad)
Hoy `media`, `watch` y `shorts` duplican casi lo mismo:
- `MediaSummary`, `MediaRow`, `NsfwFilter`
- `MEDIA_COLUMNS` / `MEDIA_FROM`
- `load_tags_for`, `iso8601_utc`, `parse_nsfw`, `parse_id`, `bad_request`

Propuesta: módulo compartido (`modules/media/shared.rs` o dentro de `media/`) con:
- `MEDIA_COLUMNS`/`MEDIA_FROM` base + extensiones por módulo (watch agrega `watch_*`, shorts omite `favorite`/`description`).
- `MediaRow` común y mapeo a `MediaSummary` por módulo (los payloads difieren).
- Helpers únicos: `parse_id`, `parse_nsfw`, `load_tags_for`, `iso8601_utc`.
- `watch` y `shorts` dejan de redefinir structs/enums.

Riesgo: bajo si se mantienen los campos exactos de cada endpoint; los tests actuales sirven de red.

### 1.2 Import / scan / autoimport
- `import/store.rs` tiene 714 líneas: separar en fases nombradas (preparar → diff con DB → persistir) y extraer helpers.
- `existing_durations(...).unwrap_or_default()` en el arranque oculta errores de DB: propagar o loguear el error.
- `VIDEO_EXTENSIONS` está repetido en `import`, `scan`, `autoimport`, `thumbnail`: centralizar en un módulo de constantes.
- `autoimport` y `scan` comparten lógica de recorrido de carpetas: evaluar helper común.

### 1.3 Watch y shorts
- Continue-watching hace queries por contenedor (N+1). Si el catálogo crece, resolver en una sola consulta o batch por `parent_id`.
- Shorts con seed carga todas las filas y ordena/recorta en Rust; se puede mover a SQL (o dejarlo si el catálogo es chico, documentándolo).
- Revisar si `fetch_in_progress` puede simplificarse al compartir el JOIN de `watch_state`.

### 1.4 Stream / thumbnails
- `parse_id` está duplicado en `media/routes.rs`, `stream/mod.rs`, `thumbnail/mod.rs`: unificar.
- `stream/range.rs` y `thumbnail` ya están bien acotados; solo reutilizar helpers.

## 2. Frontend (Expo)

### 2.1 Eliminar código muerto (bajo riesgo, alto valor)
- `src/components/media/folder-chips.tsx` (sin uso).
- Hooks/APIs sin referencias: `useScan`, `useLibraryFolders`, `scan`, `scanStatus`, `deleteMedia`, `updateMedia`, `listLibrarySeasons`, `isConfigured`, `formatBytes`, `ListLibraryParams` residual.
- Textos legacy en `config/texts.ts` (scan, ajustes viejos) y lógica asociada.
- Eliminar `useScan`/`useLibraryFolders` y tipos que dependan de ellos.

### 2.2 Simplificar `app/media/[id].tsx` (774 líneas)
- Quitar props heredadas del modo embebido: `embeddedId`, `onBack`, `onSelectMedia`, `hidePlayer`, `wantPlay`. El detalle ya es una ruta de stack (`router.push("/media/[id]")`).
- Extraer helpers de agrupado de temporadas/episodios a `utils/` (hoy duplicados).
- Dividir en subcomponentes: cabecera/banner, reproductor, lista de episodios, acciones de estado.
- Revisar si `AnimatedScreen` aporta algo en esta ruta o se puede reemplazar por animación de entrada del stack.

### 2.3 Componentes de media compartidos
- Crear `PosterImage` (o `MediaArtwork`) que centralice: `absoluteMediaUrl` + fallback `mediaThumbnailUrl`, estado de error, blur NSFW, overlay degradado SVG.
- Extraer `initialOf` y URLs de imagen repetidas entre `poster-card`, `series-card`, `continue-watching-row`, `media/[id].tsx` y `shorts`.
- Unificar el overlay de gradiente (hoy repetido con variantes web/native).

### 2.4 Deuda de lint / React Compiler
- 34 problemas preexistentes en `animated-screen.tsx`, `short-item.tsx`, `media-player.tsx`, `utils/api.ts`, `poster-grid-skeleton.tsx`, `shorts.tsx`.
- Los warnings de inmutabilidad de Reanimated (`sharedValue.value = ...` dentro de hooks) convienen resolverlos con el patrón correcto o una regla acotada, no silenciando globalmente.
- `utils/api.ts` (442 líneas): separar tipos de media y funciones por dominio (`media`, `watch`, `library`, `shorts`) si se agranda.

### 2.5 Tests
- No hay setup de tests en frontend. Agregar al menos tests unitarios para `utils/format`, agrupado de temporadas y helpers de URLs; opcionalmente un smoke test con `@testing-library/react-native`.

## 3. Docs y operación

- `docs/plan.md` y `docs/api.md` quedaron desactualizados: aún mencionan `kind`, filtros por carpeta/tipo y endpoints viejos; faltan `PATCH`/`DELETE` de media, `/api/events`, SSE, shorts con seed y scan mode. Actualizarlos a la implementación real.
- Archivar o eliminar docs obsoletos: `docs/agents.md`, `docs/backend-json-import-plan.md`, `docs/backend-mini-scan-prompt.md` (si ya no aportan).
- `README.md`: sincronizar con variables reales y flujo actual (`SCAN_ROOT`, eventos SSE, thumbnails).
- `docker-compose.yml`: mover valores hardcodeados a `.env.example` y documentar cada variable; revisar healthcheck (`curl` en imagen) y añadir `backend/.dockerignore` si corresponde.
- `expo-doctor`: actualizar los 5 paquetes con drift de versión (`expo`, `expo-blur`, `expo-router`, `@expo/ui`, `react-native-worklets`) cuando se haga la próxima pasada de dependencias.

## Orden sugerido

1. **Fase 1 — Limpieza segura:** código muerto frontend, textos legacy, `folder-chips`, docs obsoletos, constantes duplicadas en backend.
2. **Fase 2 — Backend:** módulo compartido de media + refactor de `import/store.rs` y errores de arranque. Verificar `fmt`, `clippy`, `cargo test`.
3. **Fase 3 — Frontend:** simplificar `media/[id].tsx` + `PosterImage`/overlay compartido + limpieza de lint.
4. **Fase 4 — Ops y tests:** docs sincronizadas, compose/env, tests de frontend, actualización de dependencias.

## Estado

- [x] Fase 1 — Limpieza segura.
- [x] Fase 2 — Backend: módulo compartido de media, refactor de `import/store.rs` y propagación de errores de arranque.
- [x] Fase 3 — Frontend: simplificar `media/[id].tsx`, componentes compartidos y lint.
- [x] Fase 4 — Ops y tests.
