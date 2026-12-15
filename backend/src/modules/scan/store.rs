use std::collections::{HashMap, HashSet};

use sqlx::{Sqlite, SqlitePool, Transaction};

use super::inference;
use super::walker::{FoundContainer, FoundFile, WalkResult};

pub struct PersistResult {
    pub created: i64,
    pub updated: i64,
    pub missing: i64,
}

pub async fn persist(pool: &SqlitePool, walk: &WalkResult) -> Result<PersistResult, sqlx::Error> {
    let mut transaction = pool.begin().await?;

    let before: HashSet<i64> =
        sqlx::query_as::<_, (i64,)>("SELECT id FROM media WHERE available = 1")
            .fetch_all(&mut *transaction)
            .await?
            .into_iter()
            .map(|(id,)| id)
            .collect();

    sqlx::query("UPDATE media SET available = 0 WHERE available = 1")
        .execute(&mut *transaction)
        .await?;

    let mut created = 0i64;
    let mut updated = 0i64;
    let mut container_ids: HashMap<String, i64> = HashMap::new();

    for container in &walk.containers {
        let (id, was_created) = upsert_container(&mut transaction, container).await?;
        ensure_path_tags(&mut transaction, id, &container.path).await?;
        container_ids.insert(container.path.clone(), id);
        if was_created {
            created += 1;
        } else {
            updated += 1;
        }
    }

    for file in &walk.files {
        let parent_id = file
            .parent_path
            .as_ref()
            .and_then(|path| container_ids.get(path).copied());
        let (file_id, was_created) = upsert_file(&mut transaction, file, parent_id).await?;
        if let (Some(series_id), Some(season_number)) = (parent_id, file.season_number) {
            ensure_season(&mut transaction, series_id, season_number).await?;
        }
        let directory = file
            .path
            .rsplit_once('/')
            .map(|(parent, _)| parent.to_string())
            .unwrap_or_default();
        ensure_path_tags(&mut transaction, file_id, &directory).await?;
        if was_created {
            created += 1;
        } else {
            updated += 1;
        }
    }

    // Drop season rows whose episodes are gone (renamed/removed files), so a
    // series detail never advertises empty seasons.
    sqlx::query(
        "DELETE FROM seasons WHERE NOT EXISTS (SELECT 1 FROM media \
         WHERE media.parent_id = seasons.series_id \
         AND COALESCE(media.season_number, 1) = seasons.season_number \
         AND media.available = 1)",
    )
    .execute(&mut *transaction)
    .await?;

    let after: HashSet<i64> =
        sqlx::query_as::<_, (i64,)>("SELECT id FROM media WHERE available = 1")
            .fetch_all(&mut *transaction)
            .await?
            .into_iter()
            .map(|(id,)| id)
            .collect();

    let missing = before.difference(&after).count() as i64;

    transaction.commit().await?;

    Ok(PersistResult {
        created,
        updated,
        missing,
    })
}

async fn upsert_container(
    transaction: &mut Transaction<'_, Sqlite>,
    container: &FoundContainer,
) -> Result<(i64, bool), sqlx::Error> {
    let existing =
        sqlx::query_as::<_, (i64, String)>("SELECT id, kind_source FROM media WHERE path = ?")
            .bind(&container.path)
            .fetch_optional(&mut **transaction)
            .await?;

    match existing {
        None => {
            let result = sqlx::query(
                "INSERT INTO media (path, kind, title, year, is_container, kind_source, available) \
                 VALUES (?, ?, ?, ?, 1, 'scan', 1)",
            )
            .bind(&container.path)
            .bind(container.kind.as_str())
            .bind(&container.title)
            .bind(container.year)
            .execute(&mut **transaction)
            .await?;
            Ok((result.last_insert_rowid(), true))
        }
        Some((id, kind_source)) => {
            if kind_source == "manual" {
                sqlx::query(
                    "UPDATE media SET year = ?, is_container = 1, episode_number = NULL, \
                     parent_id = NULL, duration_secs = NULL, size_bytes = NULL, mtime = NULL, \
                     available = 1, updated_at = datetime('now') WHERE id = ?",
                )
                .bind(container.year)
                .bind(id)
                .execute(&mut **transaction)
                .await?;
            } else {
                sqlx::query(
                    "UPDATE media SET kind = ?, title = ?, year = ?, is_container = 1, \
                     episode_number = NULL, parent_id = NULL, duration_secs = NULL, \
                     size_bytes = NULL, mtime = NULL, available = 1, \
                     updated_at = datetime('now') WHERE id = ?",
                )
                .bind(container.kind.as_str())
                .bind(&container.title)
                .bind(container.year)
                .bind(id)
                .execute(&mut **transaction)
                .await?;
            }
            Ok((id, false))
        }
    }
}

async fn upsert_file(
    transaction: &mut Transaction<'_, Sqlite>,
    file: &FoundFile,
    parent_id: Option<i64>,
) -> Result<(i64, bool), sqlx::Error> {
    let existing =
        sqlx::query_as::<_, (i64, String)>("SELECT id, kind_source FROM media WHERE path = ?")
            .bind(&file.path)
            .fetch_optional(&mut **transaction)
            .await?;

    match existing {
        None => {
            let result = sqlx::query(
                "INSERT INTO media (path, kind, title, duration_secs, size_bytes, mtime, year, \
                 episode_number, season_number, parent_id, is_container, kind_source, available) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 0, 'scan', 1)",
            )
            .bind(&file.path)
            .bind(file.kind.as_str())
            .bind(&file.title)
            .bind(file.duration_secs)
            .bind(file.size_bytes)
            .bind(file.mtime)
            .bind(file.year)
            .bind(file.episode_number)
            .bind(file.season_number)
            .bind(parent_id)
            .execute(&mut **transaction)
            .await?;
            Ok((result.last_insert_rowid(), true))
        }
        Some((id, kind_source)) => {
            if kind_source == "manual" {
                sqlx::query(
                    "UPDATE media SET duration_secs = ?, size_bytes = ?, mtime = ?, year = ?, \
                     episode_number = ?, season_number = ?, parent_id = ?, available = 1, \
                     updated_at = datetime('now') WHERE id = ?",
                )
                .bind(file.duration_secs)
                .bind(file.size_bytes)
                .bind(file.mtime)
                .bind(file.year)
                .bind(file.episode_number)
                .bind(file.season_number)
                .bind(parent_id)
                .bind(id)
                .execute(&mut **transaction)
                .await?;
            } else {
                sqlx::query(
                    "UPDATE media SET kind = ?, title = ?, duration_secs = ?, size_bytes = ?, \
                     mtime = ?, year = ?, episode_number = ?, season_number = ?, parent_id = ?, \
                     available = 1, updated_at = datetime('now') WHERE id = ?",
                )
                .bind(file.kind.as_str())
                .bind(&file.title)
                .bind(file.duration_secs)
                .bind(file.size_bytes)
                .bind(file.mtime)
                .bind(file.year)
                .bind(file.episode_number)
                .bind(file.season_number)
                .bind(parent_id)
                .bind(id)
                .execute(&mut **transaction)
                .await?;
            }
            Ok((id, false))
        }
    }
}

async fn ensure_season(
    transaction: &mut Transaction<'_, Sqlite>,
    series_id: i64,
    season_number: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT OR IGNORE INTO seasons (series_id, season_number) VALUES (?, ?)")
        .bind(series_id)
        .bind(season_number)
        .execute(&mut **transaction)
        .await?;
    Ok(())
}

async fn ensure_path_tags(
    transaction: &mut Transaction<'_, Sqlite>,
    media_id: i64,
    directory: &str,
) -> Result<(), sqlx::Error> {
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media_tags WHERE media_id = ?")
        .bind(media_id)
        .fetch_one(&mut **transaction)
        .await?;
    if count > 0 {
        return Ok(());
    }
    for tag in inference::path_tags(directory) {
        sqlx::query("INSERT OR IGNORE INTO tags (name) VALUES (?)")
            .bind(&tag)
            .execute(&mut **transaction)
            .await?;
        let tag_id: i64 = sqlx::query_scalar("SELECT id FROM tags WHERE name = ?")
            .bind(&tag)
            .fetch_one(&mut **transaction)
            .await?;
        sqlx::query("INSERT OR IGNORE INTO media_tags (media_id, tag_id) VALUES (?, ?)")
            .bind(media_id)
            .bind(tag_id)
            .execute(&mut **transaction)
            .await?;
    }
    Ok(())
}
