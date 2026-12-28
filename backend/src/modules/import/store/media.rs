use std::collections::{HashMap, HashSet};

use sqlx::{Sqlite, Transaction};

use super::PreparedItem;

pub(super) struct ExistingMedia {
    pub id: i64,
    pub is_container: bool,
    pub size_bytes: Option<i64>,
    pub mtime: Option<i64>,
}

pub(super) fn match_moved(
    existing: &HashMap<String, ExistingMedia>,
    items: &[PreparedItem],
) -> HashMap<String, i64> {
    let current_paths: HashSet<&str> = items
        .iter()
        .map(|prepared_item| prepared_item.item.path.as_str())
        .collect();
    let mut old_by_fingerprint: HashMap<(i64, i64), Vec<i64>> = HashMap::new();
    for (path, row) in existing {
        if current_paths.contains(path.as_str()) || row.is_container {
            continue;
        }
        if let (Some(size_bytes), Some(mtime)) = (row.size_bytes, row.mtime) {
            old_by_fingerprint
                .entry((size_bytes, mtime))
                .or_default()
                .push(row.id);
        }
    }

    let mut new_by_fingerprint: HashMap<(i64, i64), Vec<&str>> = HashMap::new();
    for prepared_item in items {
        let item = &prepared_item.item;
        if existing.contains_key(item.path.as_str())
            || item.is_container
            || !prepared_item.available
        {
            continue;
        }
        if let (Some(size_bytes), Some(mtime)) = (prepared_item.size_bytes, prepared_item.mtime) {
            new_by_fingerprint
                .entry((size_bytes, mtime))
                .or_default()
                .push(item.path.as_str());
        }
    }

    let mut moved = HashMap::new();
    for (fingerprint, old_ids) in old_by_fingerprint {
        if old_ids.len() != 1 {
            continue;
        }
        if let Some(new_paths) = new_by_fingerprint.get(&fingerprint)
            && new_paths.len() == 1
        {
            moved.insert(new_paths[0].to_string(), old_ids[0]);
        }
    }
    moved
}

pub(super) async fn persist_items(
    transaction: &mut Transaction<'_, Sqlite>,
    existing: &HashMap<String, ExistingMedia>,
    moved: &HashMap<String, i64>,
    items: &[PreparedItem],
) -> Result<(i64, i64), sqlx::Error> {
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

        let existing_id = existing
            .get(&item.path)
            .map(|row| row.id)
            .or_else(|| moved.get(&item.path).copied());
        let media_id = upsert_item(transaction, existing_id, prepared_item, parent_id).await?;
        if existing_id.is_some() {
            updated += 1;
        } else {
            created += 1;
        }

        path_to_id.insert(item.path.clone(), media_id);
        replace_tags(transaction, media_id, &item.tags).await?;
    }

    Ok((created, updated))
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
            "UPDATE media SET path = ?, title = ?, duration_secs = ?, size_bytes = ?, \
             mtime = ?, year = NULL, episode_number = NULL, season_number = NULL, \
             parent_id = ?, is_container = ?, available = ?, updated_at = datetime('now') \
             WHERE id = ?",
        )
        .bind(&item.path)
        .bind(&item.title)
        .bind(item.duration_secs)
        .bind(prepared_item.size_bytes)
        .bind(prepared_item.mtime)
        .bind(parent_id)
        .bind(i64::from(item.is_container))
        .bind(i64::from(prepared_item.available))
        .bind(existing_id)
        .execute(&mut **transaction)
        .await?;
        return Ok(existing_id);
    }

    let result = sqlx::query(
        "INSERT INTO media (path, title, description, duration_secs, size_bytes, mtime, \
         year, episode_number, season_number, parent_id, is_container, available, \
         created_at, updated_at) \
         VALUES (?, ?, NULL, ?, ?, ?, NULL, NULL, NULL, ?, ?, ?, \
         CASE WHEN ? IS NOT NULL \
         THEN strftime('%Y-%m-%dT%H:%M:%SZ', ?, 'unixepoch') \
         ELSE strftime('%Y-%m-%dT%H:%M:%SZ', 'now') END, datetime('now'))",
    )
    .bind(&item.path)
    .bind(&item.title)
    .bind(item.duration_secs)
    .bind(prepared_item.size_bytes)
    .bind(prepared_item.mtime)
    .bind(parent_id)
    .bind(i64::from(item.is_container))
    .bind(i64::from(prepared_item.available))
    .bind(prepared_item.mtime)
    .bind(prepared_item.mtime)
    .execute(&mut **transaction)
    .await?;
    Ok(result.last_insert_rowid())
}

pub(super) async fn cleanup_orphan_tags(
    transaction: &mut Transaction<'_, Sqlite>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "DELETE FROM tags WHERE NOT EXISTS (SELECT 1 FROM media_tags mt WHERE mt.tag_id = tags.id)",
    )
    .execute(&mut **transaction)
    .await?;
    Ok(())
}

pub(super) async fn delete_absent(
    transaction: &mut Transaction<'_, Sqlite>,
    existing: &HashMap<String, ExistingMedia>,
    moved: &HashMap<String, i64>,
    items: &[PreparedItem],
) -> Result<i64, sqlx::Error> {
    let current_paths: HashSet<&str> = items
        .iter()
        .map(|prepared_item| prepared_item.item.path.as_str())
        .collect();
    let moved_ids: HashSet<i64> = moved.values().copied().collect();
    let absent: Vec<i64> = existing
        .iter()
        .filter(|(path, row)| {
            !current_paths.contains(path.as_str()) && !moved_ids.contains(&row.id)
        })
        .map(|(_, row)| row.id)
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
    sqlx::query("DELETE FROM media_tags WHERE media_id = ? AND source = 'scan'")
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
        sqlx::query(
            "INSERT OR IGNORE INTO media_tags (media_id, tag_id, source) VALUES (?, ?, 'scan')",
        )
        .bind(media_id)
        .bind(tag_id)
        .execute(&mut **transaction)
        .await?;
    }

    Ok(())
}
