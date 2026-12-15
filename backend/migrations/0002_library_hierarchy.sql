-- Jerarquia de biblioteca: entidad (contenedor o archivo suelto) -> temporada -> episodio (archivo).
-- `media` sigue siendo la tabla de archivos/contenedores para no romper stream,
-- thumbnail ni watch_state (todos indexados por media.id). La temporada de un
-- episodio vive en media.season_number; `seasons` guarda metadatos por temporada
-- (hoy solo el titulo opcional; 0 = especiales).
ALTER TABLE media ADD COLUMN season_number INTEGER;

CREATE TABLE seasons (
  id            INTEGER PRIMARY KEY,
  series_id     INTEGER NOT NULL REFERENCES media(id) ON DELETE CASCADE,
  season_number INTEGER NOT NULL,
  title         TEXT,
  UNIQUE (series_id, season_number)
);

CREATE INDEX seasons_series_idx ON seasons(series_id, season_number);
CREATE INDEX media_season_idx ON media(parent_id, season_number, episode_number);

-- Backfill: los episodios ya indexados sin temporada quedan en la temporada 1
-- y se crea su fila de temporada para que el detalle los agrupe igual que antes.
UPDATE media SET season_number = 1
WHERE parent_id IS NOT NULL AND season_number IS NULL;

INSERT OR IGNORE INTO seasons (series_id, season_number)
SELECT parent_id, season_number
FROM media
WHERE parent_id IS NOT NULL AND season_number IS NOT NULL
GROUP BY parent_id, season_number;
