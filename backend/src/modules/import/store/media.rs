use std::collections::{HashMap, HashSet};

use sqlx::{Sqlite, Transaction};

use super::PreparedItem;

pub(super) async fn persist_items(
    transaction: &mut Transaction<'_, Sqlite>,
    existing: &HashMap<String, i64>,
    items: &[PreparedItem],
) -> Result<(HashMap<String, i64>, i64, i64), sqlx::Error> {
    let mut path_to_id: HashMap<String, i64> = HashMap::new();
    let mut created = 0i64;
    let mut updated = 0i64;

    for index in depth_order(items) {
        let prepared_item = &items[index];
        let item = &prepared_item.item;
        let parent_id = item
            .parent_path
            .as_deref()
            .and_then(|path| path_to_id.get(path).copied());

        let existing_id = existing.get(&item.path).copied();
        let media_id = upsert_item(transaction, existing_id, prepared_item, parent_id).await?;
        if existing_id.is_some() {
            updated += 1;
        } else {
            created += 1;
        }

        path_to_id.insert(item.path.clone(), media_id);
        replace_tags(transaction, media_id, &item.tags).await?;
    }

    Ok((path_to_id, created, updated))
}

async fn upsert_item(
    transaction: &mut Transaction<'_, Sqlite>,
    existing_id: Option<i64>,
    prepared_item: &PreparedItem,
    parent_id: Option<i64>,
) -> Result<i64, sqlx::Error> {
    let item = &prepared_item.item;
    if let Some(existing_id) = existing_id {
        sqlx::query(
            "UPDATE media SET title = ?, description = ?, rating_url = ?, \
             thumbnail_path = ?, banner_path = ?, duration_secs = ?, size_bytes = ?, mtime = ?, \
             year = ?, episode_number = ?, season_number = ?, parent_id = ?, is_container = ?, \
             available = ?, updated_at = datetime('now') WHERE id = ?",
        )
        .bind(&item.title)
        .bind(&item.description)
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
        .execute(&mut **transaction)
        .await?;
        return Ok(existing_id);
    }

    let result = sqlx::query(
        "INSERT INTO media (path, title, description, rating_url, thumbnail_path, \
         banner_path, duration_secs, size_bytes, mtime, year, episode_number, season_number, \
         parent_id, is_container, available, created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, \
         COALESCE(?, CASE WHEN ? IS NOT NULL \
         THEN strftime('%Y-%m-%dT%H:%M:%SZ', ?, 'unixepoch') \
         ELSE strftime('%Y-%m-%dT%H:%M:%SZ', 'now') END), datetime('now'))",
    )
    .bind(&item.path)
    .bind(&item.title)
    .bind(&item.description)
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
    .execute(&mut **transaction)
    .await?;
    Ok(result.last_insert_rowid())
}

pub(super) async fn replace_seasons(
    transaction: &mut Transaction<'_, Sqlite>,
    items: &[PreparedItem],
    path_to_id: &HashMap<String, i64>,
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM seasons")
        .execute(&mut **transaction)
        .await?;
    for prepared_item in items {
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
            .execute(&mut **transaction)
            .await?;
    }
    Ok(())
}

pub(super) async fn delete_absent(
    transaction: &mut Transaction<'_, Sqlite>,
    existing: &HashMap<String, i64>,
    items: &[PreparedItem],
) -> Result<i64, sqlx::Error> {
    let current_paths: HashSet<&str> = items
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
            .execute(&mut **transaction)
            .await?;
    }
    Ok(removed)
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
