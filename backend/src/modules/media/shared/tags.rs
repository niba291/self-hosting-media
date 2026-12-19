use std::collections::HashMap;

use sqlx::{QueryBuilder, SqlitePool};

pub async fn load_tags(pool: &SqlitePool, media_id: i64) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar::<_, String>(
        "SELECT t.name FROM media_tags mt JOIN tags t ON t.id = mt.tag_id WHERE mt.media_id = ? ORDER BY t.name COLLATE NOCASE ASC, t.name ASC",
    )
    .bind(media_id)
    .fetch_all(pool)
    .await
}

pub async fn load_tags_for(
    pool: &SqlitePool,
    media_ids: &[i64],
) -> Result<HashMap<i64, Vec<String>>, sqlx::Error> {
    let mut map: HashMap<i64, Vec<String>> = HashMap::new();
    if media_ids.is_empty() {
        return Ok(map);
    }

    let mut builder = QueryBuilder::new(
        "SELECT mt.media_id, t.name FROM media_tags mt JOIN tags t ON t.id = mt.tag_id WHERE mt.media_id IN (",
    );
    {
        let mut separated = builder.separated(", ");
        for id in media_ids {
            separated.push_bind(*id);
        }
    }
    builder.push(") ORDER BY t.name COLLATE NOCASE ASC, t.name ASC");

    let rows = builder
        .build_query_as::<(i64, String)>()
        .fetch_all(pool)
        .await?;

    for (media_id, name) in rows {
        map.entry(media_id).or_default().push(name);
    }

    Ok(map)
}
