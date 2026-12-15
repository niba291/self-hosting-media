use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::UNIX_EPOCH;

use sqlx::{Sqlite, SqlitePool, Transaction};

use super::parser::{LibraryDocument, LibraryItem};

#[derive(Debug)]
pub struct PreparedItem {
    pub item: LibraryItem,
    pub available: bool,
    pub size_bytes: Option<i64>,
    pub mtime: Option<i64>,
    pub warning: Option<String>,
}

#[derive(Debug)]
pub struct PreparedImport {
    pub items: Vec<PreparedItem>,
    pub warnings: i64,
}

#[derive(Debug)]
pub struct PersistOutcome {
    pub run_id: i64,
    pub found: i64,
    pub created: i64,
    pub updated: i64,
    pub removed: i64,
    pub warnings: i64,
    pub errors: i64,
    pub message: Option<String>,
}

pub async fn prepare(document: LibraryDocument, media_root: &Path) -> PreparedImport {
    let root = tokio::fs::canonicalize(media_root).await.ok();
    let mut items = Vec::with_capacity(document.items.len());
    let mut warnings = 0i64;

    for item in document.items {
        let mut available = false;
        let mut size_bytes = None;
        let mut mtime = None;
        let mut warning = None;

        match &root {
            None => {
                warning = Some("MEDIA_ROOT is unavailable".to_string());
            }
            Some(root) => {
                let candidate = root.join(&item.path);
                match tokio::fs::canonicalize(&candidate).await {
                    Ok(canonical) => {
                        if !canonical.starts_with(root) {
                            warning = Some("path escapes MEDIA_ROOT".to_string());
                        } else {
                            match tokio::fs::metadata(&canonical).await {
                                Ok(metadata) => {
                                    let type_ok = if item.is_container {
                                        metadata.is_dir()
                                    } else {
                                        metadata.is_file()
                                    };
                                    if !type_ok {
                                        warning = Some(if item.is_container {
                                            "path is not a directory".to_string()
                                        } else {
                                            "path is not a file".to_string()
                                        });
                                    } else {
                                        available = true;
                                        if !item.is_container {
                                            size_bytes = Some(metadata.len() as i64);
                                        }
                                        mtime = metadata
                                            .modified()
                                            .ok()
                                            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                                            .map(|duration| duration.as_secs() as i64);
                                    }
                                }
                                Err(error) => {
                                    warning = Some(format!("failed to read metadata: {error}"));
                                }
                            }
                        }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                        warning = Some("path not found".to_string());
                    }
                    Err(error) => {
                        warning = Some(format!("failed to resolve path: {error}"));
                    }
                }
            }
        }

        if warning.is_some() {
            warnings += 1;
        }

        items.push(PreparedItem {
            item,
            available,
            size_bytes,
            mtime,
            warning,
        });
    }

    PreparedImport { items, warnings }
}

pub async fn persist(
    pool: &SqlitePool,
    prepared: &PreparedImport,
    json_hash: &str,
) -> Result<PersistOutcome, sqlx::Error> {
    let started_at: String = sqlx::query_scalar("SELECT strftime('%Y-%m-%dT%H:%M:%SZ', 'now')")
        .fetch_one(pool)
        .await?;

    let existing: HashMap<String, i64> =
        sqlx::query_as::<_, (String, i64)>("SELECT path, id FROM media")
            .fetch_all(pool)
            .await?
            .into_iter()
            .collect();

    let mut transaction = pool.begin().await?;
    let order = depth_order(&prepared.items);
    let mut path_to_id: HashMap<String, i64> = HashMap::new();
    let mut created = 0i64;
    let mut updated = 0i64;

    for index in order {
        let prepared_item = &prepared.items[index];
        let item = &prepared_item.item;
        let parent_id = item
            .parent_path
            .as_deref()
            .and_then(|path| path_to_id.get(path).copied());

        let media_id = if let Some(&existing_id) = existing.get(&item.path) {
            sqlx::query(
                "UPDATE media SET kind = ?, title = ?, description = ?, nsfw = ?, rating_url = ?, \
                 thumbnail_path = ?, banner_path = ?, duration_secs = ?, size_bytes = ?, mtime = ?, \
                 year = ?, episode_number = ?, season_number = ?, parent_id = ?, is_container = ?, \
                 available = ?, updated_at = datetime('now') WHERE id = ?",
            )
            .bind(&item.kind)
            .bind(&item.title)
            .bind(&item.description)
            .bind(i64::from(item.nsfw))
            .bind(&item.rating_url)
            .bind(&item.poster_path)
            .bind(&item.banner_path)
            .bind(item.duration_secs)
            .bind(prepared_item.size_bytes)
            .bind(prepared_item.mtime)
            .bind(item.year)
            .bind(item.episode_number)
            .bind(item.season_number)
            .bind(parent_id)
            .bind(i64::from(item.is_container))
            .bind(i64::from(prepared_item.available))
            .bind(existing_id)
            .execute(&mut *transaction)
            .await?;
            updated += 1;
            existing_id
        } else {
            let result = sqlx::query(
                "INSERT INTO media (path, kind, title, description, nsfw, rating_url, thumbnail_path, \
                 banner_path, duration_secs, size_bytes, mtime, year, episode_number, season_number, \
                 parent_id, is_container, available, created_at, updated_at) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, \
                 COALESCE(?, CASE WHEN ? IS NOT NULL \
                 THEN strftime('%Y-%m-%dT%H:%M:%SZ', ?, 'unixepoch') \
                 ELSE strftime('%Y-%m-%dT%H:%M:%SZ', 'now') END), datetime('now'))",
            )
            .bind(&item.path)
            .bind(&item.kind)
            .bind(&item.title)
            .bind(&item.description)
            .bind(i64::from(item.nsfw))
            .bind(&item.rating_url)
            .bind(&item.poster_path)
            .bind(&item.banner_path)
            .bind(item.duration_secs)
            .bind(prepared_item.size_bytes)
            .bind(prepared_item.mtime)
            .bind(item.year)
            .bind(item.episode_number)
            .bind(item.season_number)
            .bind(parent_id)
            .bind(i64::from(item.is_container))
            .bind(i64::from(prepared_item.available))
            .bind(&item.added_at)
            .bind(prepared_item.mtime)
            .bind(prepared_item.mtime)
            .execute(&mut *transaction)
            .await?;
            created += 1;
            result.last_insert_rowid()
        };

        path_to_id.insert(item.path.clone(), media_id);
        replace_tags(&mut transaction, media_id, &item.tags).await?;
    }

    sqlx::query("DELETE FROM seasons")
        .execute(&mut *transaction)
        .await?;
    for prepared_item in &prepared.items {
        let item = &prepared_item.item;
        let (Some(parent_path), Some(season_number)) =
            (item.parent_path.as_deref(), item.season_number)
        else {
            continue;
        };
        let Some(&parent_id) = path_to_id.get(parent_path) else {
            continue;
        };
        sqlx::query("INSERT OR IGNORE INTO seasons (series_id, season_number) VALUES (?, ?)")
            .bind(parent_id)
            .bind(season_number)
            .execute(&mut *transaction)
            .await?;
    }

    let current_paths: HashSet<&str> = prepared
        .items
        .iter()
        .map(|prepared_item| prepared_item.item.path.as_str())
        .collect();
    let absent: Vec<i64> = existing
        .iter()
        .filter(|(path, _)| !current_paths.contains(path.as_str()))
        .map(|(_, id)| *id)
        .collect();
    let removed = absent.len() as i64;
    for id in absent {
        sqlx::query("DELETE FROM media WHERE id = ?")
            .bind(id)
            .execute(&mut *transaction)
            .await?;
    }

    let found = prepared.items.len() as i64;
    let warnings = prepared.warnings;
    let errors = 0i64;
    let message = import_message(warnings);
    let result = sqlx::query(
        "INSERT INTO import_runs (started_at, ended_at, json_hash, found, created, updated, removed, \
         warnings, errors, status, message) \
         VALUES (?, strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), ?, ?, ?, ?, ?, ?, ?, 'ok', ?)",
    )
    .bind(&started_at)
    .bind(json_hash)
    .bind(found)
    .bind(created)
    .bind(updated)
    .bind(removed)
    .bind(warnings)
    .bind(errors)
    .bind(&message)
    .execute(&mut *transaction)
    .await?;
    let run_id = result.last_insert_rowid();

    transaction.commit().await?;

    Ok(PersistOutcome {
        run_id,
        found,
        created,
        updated,
        removed,
        warnings,
        errors,
        message,
    })
}

pub async fn record_error_run(
    pool: &SqlitePool,
    json_hash: Option<&str>,
    found: i64,
    message: &str,
) -> Result<i64, sqlx::Error> {
    let result = sqlx::query(
        "INSERT INTO import_runs (started_at, ended_at, json_hash, found, errors, status, message) \
         VALUES (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), \
         strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), ?, ?, 1, 'error', ?)",
    )
    .bind(json_hash)
    .bind(found)
    .bind(message)
    .execute(pool)
    .await?;
    Ok(result.last_insert_rowid())
}

fn import_message(warnings: i64) -> Option<String> {
    if warnings == 0 {
        None
    } else {
        Some(format!("imported with {warnings} warning(s)"))
    }
}

fn depth_order(items: &[PreparedItem]) -> Vec<usize> {
    let index_by_path: HashMap<&str, usize> = items
        .iter()
        .enumerate()
        .map(|(index, prepared_item)| (prepared_item.item.path.as_str(), index))
        .collect();
    let depths: Vec<usize> = (0..items.len())
        .map(|index| {
            let mut depth = 0usize;
            let mut current = items[index].item.parent_path.as_deref();
            while let Some(parent_path) = current {
                depth += 1;
                current = index_by_path
                    .get(parent_path)
                    .and_then(|&parent_index| items[parent_index].item.parent_path.as_deref());
            }
            depth
        })
        .collect();

    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|&left, &right| {
        depths[left]
            .cmp(&depths[right])
            .then_with(|| items[left].item.path.cmp(&items[right].item.path))
    });
    order
}

async fn replace_tags(
    transaction: &mut Transaction<'_, Sqlite>,
    media_id: i64,
    tags: &[String],
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM media_tags WHERE media_id = ?")
        .bind(media_id)
        .execute(&mut **transaction)
        .await?;

    for name in tags {
        sqlx::query(
            "INSERT INTO tags (name) SELECT ? WHERE NOT EXISTS \
             (SELECT 1 FROM tags WHERE name = ? COLLATE NOCASE)",
        )
        .bind(name)
        .bind(name)
        .execute(&mut **transaction)
        .await?;
        let tag_id: i64 =
            sqlx::query_scalar("SELECT id FROM tags WHERE name = ? COLLATE NOCASE LIMIT 1")
                .bind(name)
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
