# Prompt — mini-scan de contenedores en el importador JSON

Documento de traspaso. La fuente de verdad del diseño es
`docs/backend-json-import-plan.md` (secciones 3, 4, 5 y 9). Este archivo solo
agrega el estado actual del código y el alcance exacto del cambio.

## Estado actual

El backend ya es JSON-first: no existe el módulo `scan`, la API expone
`POST /api/import` y `GET /api/import/status`, y el esquema limpio ya está en
`backend/migrations/0001_init.sql`.

Lo que falta es el mini-scan: hoy `expandChildren` no existe en el parser, así
que un contenedor sin hijos explícitos queda vacío.

Archivos relevantes:

- `backend/src/modules/import/parser.rs`: `RawItem`, `LibraryItem`,
  `parse_library`, `parse_item`, `validate_parents`, `validate_relative_path`.
- `backend/src/modules/import/store.rs`: `prepare` (canonicaliza + `stat`),
  `persist` (upsert transaccional, tags, seasons, espejo de borrado).
- `backend/src/modules/import/mod.rs`: `ImportResult`, `ImportRunSummary`,
  `run_import_inner`.
- `backend/src/modules/import/tests.rs`: `TestEnv` con `root`, `file`, `dir`,
  `write_json`, `post("/api/import")`.
- `backend/migrations/0001_init.sql`: tabla `import_runs`.

## Alcance

Solo `backend/src/modules/import/**` y `backend/migrations/0001_init.sql`.
No tocar frontend, `docs/api.md` ni `docs/plan.md` en este cambio. No commits, no
comentarios nuevos en el código.

## Cambios requeridos

### 1. Parser

- Agregar `expandChildren` opcional a `RawItem` y el modo correspondiente a
  `LibraryItem` (`direct` | `recursive`, enum propio).
- Validar y devolver `400` si:
  - `expandChildren` aparece en un item con `isContainer: false`;
  - el `kind` del contenedor no es `short` ni `video`;
  - el valor no es exactamente `"direct"` o `"recursive"`.
- El resto de las validaciones actuales no cambia.

### 2. Expansión

Implementar la expansión antes de calcular disponibilidad, dentro de
`store::prepare`, con estas reglas:

- Base: `MEDIA_ROOT`; rutas relativas con `/`.
- `direct`: archivos de video directos en la carpeta del contenedor.
- `recursive`: todos los archivos de video descendientes, sin descender en
  subcarpetas que estén declaradas como contenedor explícito en el JSON.
- Extensiones, sin distinguir mayúsculas: `mp4`, `mkv`, `webm`, `mov`, `avi`,
  `m4v`, `ogv`, `ts`.
- Ignorar entradas ocultas (nombre que empieza con `.`), `@eaDir`, `#recycle`,
  archivos terminados en `.part`, `.tmp` y `.!qb`.
- No seguir symlinks; validar igual que hoy que la ruta canónica quede dentro de
  `MEDIA_ROOT`.
- Descartar un hijo generado si su `path` ya está declarado explícitamente.
- Hijo generado: `kind` y `tags` del contenedor; `parentPath` = contenedor;
  `isContainer: false`; título = nombre sin extensión con `_` y `.` convertidos
  en espacios y `trim()`; sin temporada, episodio, año, duración, descripción,
  `ratingUrl`, `nsfw` ni artwork.
- Orden determinista por `path`.
- Warnings: si el contenedor no existe o no es directorio, no agregar warning
  extra (ya lo reporta la validación actual); si la carpeta existe pero una
  subcarpeta no se puede leer, sumar **un** warning por contenedor y continuar.

### 3. Persistencia y respuesta

- `expanded` cuenta solo los hijos generados que se persisten; los descartados
  por entrada explícita no cuentan.
- Agregar `expanded INTEGER NOT NULL DEFAULT 0` a `import_runs` en
  `0001_init.sql` (esquema limpio; la base se resetea manualmente).
- Propagar `expanded` en `PersistOutcome`, `ImportResult`, `ImportRunSummary` y
  en el `INSERT`/`SELECT` de `import_runs`. El JSON de la API usa `camelCase`.
- `found` sigue siendo la cantidad total de items importados, incluidos los
  expandidos.

## Tests

Agregar en `backend/src/modules/import/tests.rs`, manteniendo el estilo de
`TestEnv`:

- `expandChildren: "direct"` crea solo los hijos directos y no entra en
  subcarpetas.
- `expandChildren: "recursive"` incluye subcarpetas y no entra en un contenedor
  explícito anidado.
- El hijo hereda `kind` y tags del contenedor y arma el título desde el nombre.
- Un `path` declarado explícitamente gana sobre el archivo descubierto.
- Ignora ocultos, `@eaDir`, `#recycle`, `.part`, `.tmp`, `.!qb` y archivos que no
  son de video.
- `expanded` correcto en `ImportResult` y en `/api/import/status`.
- `expandChildren` inválido (`isContainer: false`, `kind: "series"`, valor
  desconocido) devuelve `400` y no modifica la base.
- Contenedor inexistente: warning del contenedor, sin hijos y sin warning extra.
- Segunda importación conserva IDs y `watch_state` de los hijos expandidos.

## Verificación

Desde `backend/`:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Los tres deben quedar limpios. No se aceptan warnings nuevos.

## Reporte esperado

- Archivos tocados.
- Comandos ejecutados y resultado.
- Cantidad de tests antes y después.
- Decisiones tomadas donde el plan no era explícito.
- Desvíos o pendientes.

## Prompt listo para copiar

```text
Repo: /mnt/DiscoExterno/proyectos/personal/self-hosting-media

Leé docs/backend-json-import-plan.md, docs/backend-mini-scan-prompt.md y
backend/src/modules/import/*.rs antes de tocar nada. El backend ya es JSON-first
y el importador transaccional funciona; lo único que falta es el mini-scan
declarativo de contenedores.

Implementá `expandChildren` en el importador:

1. Parser (`parser.rs`): agregá `expandChildren` opcional a `RawItem` y el modo
   a `LibraryItem`. Validá `400` si aparece en un item que no es contenedor, si
   el contenedor no es `short`/`video`, o si el valor no es "direct"/"recursive".
2. Expansión (`store.rs`, dentro de `prepare`): `direct` lista archivos de video
   directos; `recursive` recorre descendientes sin entrar en subcarpetas
   declaradas como contenedor explícito. Extensiones mp4, mkv, webm, mov, avi,
   m4v, ogv y ts, sin distinguir mayúsculas. Ignorá ocultos, @eaDir, #recycle,
   .part, .tmp y .!qb. No sigas symlinks y validá que la ruta canónica quede
   dentro de MEDIA_ROOT. Si el path ya está declarado explícitamente, gana la
   entrada explícita. El hijo hereda kind y tags del contenedor, cuelga de él,
   no es contenedor, no tiene temporada/episodio/año/duración/descripción/
   ratingUrl/nsfw/artwork, y su título es el nombre sin extensión con `_` y `.`
   convertidos en espacios y trim. Orden determinista por path. Si el contenedor
   no existe no agregues warning extra; si una subcarpeta no se puede leer,
   sumá un warning por contenedor y seguí.
3. Persistencia: agregá la columna `expanded` a import_runs en
   backend/migrations/0001_init.sql, contá solo hijos generados que se
   persisten, y propagá `expanded` por PersistOutcome, ImportResult,
   ImportRunSummary y el INSERT/SELECT de import_runs (JSON camelCase).

Agregá los tests del documento: direct, recursive con contenedor anidado,
herencia de kind/tags y título, entrada explícita gana, filtros de archivos
ignorados, contador expanded en API, errores 400 sin tocar la base, contenedor
inexistente, y segunda importación que conserva IDs y watch_state.

Alcance: solo backend/src/modules/import/** y backend/migrations/0001_init.sql.
No toques frontend, docs/api.md ni docs/plan.md. No commits. No agregues
comentarios nuevos.

Verificá desde backend/: cargo fmt --check, cargo clippy --all-targets -- -D
warnings y cargo test, todo limpio. Reportá archivos tocados, comandos y
resultados, tests antes/después, decisiones y desvíos.
```
