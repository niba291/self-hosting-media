CREATE TABLE media (
  id             INTEGER PRIMARY KEY,
  path           TEXT NOT NULL UNIQUE,
  kind           TEXT NOT NULL CHECK (kind IN ('movie','series','anime','short')),
  title          TEXT NOT NULL,
  description    TEXT,
  nsfw           INTEGER NOT NULL DEFAULT 0,
  rating_url     TEXT,
  banner_path    TEXT,
  thumbnail_path TEXT,
  duration_secs  REAL,
  size_bytes     INTEGER,
  mtime          INTEGER,
  year           INTEGER,
  episode_number INTEGER,
  parent_id      INTEGER REFERENCES media(id) ON DELETE CASCADE,
  is_container   INTEGER NOT NULL DEFAULT 0,
  kind_source    TEXT NOT NULL DEFAULT 'scan' CHECK (kind_source IN ('scan','manual')),
  available      INTEGER NOT NULL DEFAULT 1,
  created_at     TEXT NOT NULL DEFAULT (datetime('now')),
  updated_at     TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX media_kind_idx   ON media(kind);
CREATE INDEX media_parent_idx ON media(parent_id);

CREATE TABLE tags (
  id   INTEGER PRIMARY KEY,
  name TEXT NOT NULL UNIQUE
);

CREATE TABLE media_tags (
  media_id INTEGER NOT NULL REFERENCES media(id) ON DELETE CASCADE,
  tag_id   INTEGER NOT NULL REFERENCES tags(id)  ON DELETE CASCADE,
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

CREATE TABLE scan_runs (
  id         INTEGER PRIMARY KEY,
  started_at TEXT NOT NULL,
  ended_at   TEXT,
  found      INTEGER NOT NULL DEFAULT 0,
  created    INTEGER NOT NULL DEFAULT 0,
  updated    INTEGER NOT NULL DEFAULT 0,
  missing    INTEGER NOT NULL DEFAULT 0,
  errors     INTEGER NOT NULL DEFAULT 0,
  message    TEXT
);
