use std::path::PathBuf;
use std::str::FromStr;
use std::time::Duration;

use anyhow::{Context, Result};
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use sqlx::{Acquire, SqlitePool};

const BUSY_TIMEOUT: Duration = Duration::from_secs(10);

pub async fn connect(database_url: &str) -> Result<SqlitePool> {
    if let Some(path) = database_file(database_url)
        && let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("failed to create database directory {}", parent.display()))?;
    }

    let options = SqliteConnectOptions::from_str(database_url)
        .with_context(|| format!("invalid DATABASE_URL {database_url:?}"))?
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(BUSY_TIMEOUT)
        .foreign_keys(true);

    SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await
        .with_context(|| format!("failed to connect to database {database_url:?}"))
}

pub async fn migrate(pool: &SqlitePool) -> Result<()> {
    sqlx::migrate!("./migrations")
        .run(pool)
        .await
        .context("failed to run database migrations")?;
    ensure_video_kind(pool).await
}

/// Add the `video` kind. SQLite cannot alter a CHECK constraint, so `media`
/// is rebuilt once: this must run on a dedicated connection with foreign keys
/// disabled *before* the transaction starts (the pragma is a no-op inside
/// one), plus `legacy_alter_table` so renaming the old table does not rewrite
/// the FK references of `seasons`/`media_tags`/`watch_state` to the old name.
async fn ensure_video_kind(pool: &SqlitePool) -> Result<()> {
    let mut conn = pool
        .acquire()
        .await
        .context("acquire migration connection")?;

    let definition: Option<String> =
        sqlx::query_scalar("SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'media'")
            .fetch_optional(&mut *conn)
            .await?;
    if definition
        .as_deref()
        .is_some_and(|sql| sql.contains("'video'"))
    {
        return Ok(());
    }

    sqlx::query("PRAGMA foreign_keys = OFF")
        .execute(&mut *conn)
        .await?;
    sqlx::query("PRAGMA legacy_alter_table = ON")
        .execute(&mut *conn)
        .await?;

    let rebuild = async {
        let mut tx = conn.begin().await?;
        for statement in REBUILD_MEDIA_STATEMENTS {
            sqlx::query(statement).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok::<(), anyhow::Error>(())
    }
    .await;

    let _ = sqlx::query("PRAGMA legacy_alter_table = OFF")
        .execute(&mut *conn)
        .await;
    let _ = sqlx::query("PRAGMA foreign_keys = ON")
        .execute(&mut *conn)
        .await;

    rebuild.context("rebuild media table with video kind")?;

    let violations: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM pragma_foreign_key_check")
        .fetch_one(&mut *conn)
        .await?;
    if violations > 0 {
        anyhow::bail!("foreign key violations after media rebuild: {violations}");
    }
    Ok(())
}

const REBUILD_MEDIA_STATEMENTS: &[&str] = &[
    "ALTER TABLE media RENAME TO media_old",
    "CREATE TABLE media (
       id             INTEGER PRIMARY KEY,
       path           TEXT NOT NULL UNIQUE,
       kind           TEXT NOT NULL CHECK (kind IN ('movie','series','anime','short','video')),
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
       season_number  INTEGER,
       parent_id      INTEGER REFERENCES media(id) ON DELETE CASCADE,
       is_container   INTEGER NOT NULL DEFAULT 0,
       kind_source    TEXT NOT NULL DEFAULT 'scan' CHECK (kind_source IN ('scan','manual')),
       available      INTEGER NOT NULL DEFAULT 1,
       created_at     TEXT NOT NULL DEFAULT (datetime('now')),
       updated_at     TEXT NOT NULL DEFAULT (datetime('now'))
     )",
    "INSERT INTO media (id, path, kind, title, description, nsfw, rating_url, banner_path,
                        thumbnail_path, duration_secs, size_bytes, mtime, year, episode_number,
                        season_number, parent_id, is_container, kind_source, available,
                        created_at, updated_at)
     SELECT id, path, kind, title, description, nsfw, rating_url, banner_path,
            thumbnail_path, duration_secs, size_bytes, mtime, year, episode_number,
            season_number, parent_id, is_container, kind_source, available,
            created_at, updated_at
     FROM media_old
     ORDER BY is_container DESC, id ASC",
    "DROP TABLE media_old",
    "CREATE INDEX media_kind_idx   ON media(kind)",
    "CREATE INDEX media_parent_idx ON media(parent_id)",
    "CREATE INDEX media_season_idx ON media(parent_id, season_number, episode_number)",
];

fn database_file(database_url: &str) -> Option<PathBuf> {
    let rest = database_url
        .strip_prefix("sqlite://")
        .or_else(|| database_url.strip_prefix("sqlite:"))?;
    let path = rest.split('?').next().unwrap_or_default();

    if path.is_empty() || path == ":memory:" {
        None
    } else {
        Some(PathBuf::from(path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_absolute_database_path() {
        assert_eq!(
            database_file("sqlite:///tmp/b0-test/library.db?mode=rwc"),
            Some(PathBuf::from("/tmp/b0-test/library.db"))
        );
    }

    #[test]
    fn ignores_in_memory_database() {
        assert_eq!(database_file("sqlite::memory:"), None);
        assert_eq!(database_file("sqlite://:memory:"), None);
    }
}
