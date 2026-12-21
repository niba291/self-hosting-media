use sqlx::{FromRow, QueryBuilder, SqlitePool};

use super::models::WatchStateBody;
use crate::modules::media::shared::{
    MEDIA_COLUMNS, MEDIA_FROM, MediaRow, apply_exclude_container_ids, iso8601_utc,
};

#[derive(Debug, FromRow)]
pub struct WatchRow {
    pub position_secs: f64,
    pub duration_secs: Option<f64>,
    pub status: String,
    pub favorite: i64,
    pub updated_at: String,
}

impl WatchRow {
    pub fn to_body(&self) -> WatchStateBody {
        WatchStateBody {
            position_secs: self.position_secs,
            duration_secs: self.duration_secs,
            status: self.status.clone(),
            favorite: self.favorite != 0,
            updated_at: iso8601_utc(&self.updated_at),
        }
    }
}

pub fn default_watch_body(media_updated_at: &str) -> WatchStateBody {
    WatchStateBody {
        position_secs: 0.0,
        duration_secs: None,
        status: "none".to_string(),
        favorite: false,
        updated_at: iso8601_utc(media_updated_at),
    }
}

pub async fn fetch_media_updated_at(
    pool: &SqlitePool,
    id: i64,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar::<_, String>("SELECT updated_at FROM media WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn fetch_watch_row(
    pool: &SqlitePool,
    media_id: i64,
) -> Result<Option<WatchRow>, sqlx::Error> {
    sqlx::query_as::<_, WatchRow>(
        "SELECT position_secs, duration_secs, status, favorite, updated_at FROM watch_state WHERE media_id = ?",
    )
    .bind(media_id)
    .fetch_optional(pool)
    .await
}

pub async fn upsert_watch_row(
    pool: &SqlitePool,
    media_id: i64,
    position_secs: f64,
    duration_secs: Option<f64>,
    status: &str,
    favorite: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO watch_state (media_id, position_secs, duration_secs, status, favorite, favorited_at, updated_at) \
         VALUES (?, ?, ?, ?, ?, CASE WHEN ? THEN strftime('%Y-%m-%d %H:%M:%f', 'now') ELSE NULL END, datetime('now')) \
         ON CONFLICT(media_id) DO UPDATE SET \
         position_secs = excluded.position_secs, \
         duration_secs = excluded.duration_secs, \
         status = excluded.status, \
         favorited_at = CASE \
           WHEN excluded.favorite = 0 THEN NULL \
           WHEN watch_state.favorite = 1 THEN COALESCE(watch_state.favorited_at, excluded.favorited_at) \
           ELSE excluded.favorited_at \
         END, \
         favorite = excluded.favorite, \
         updated_at = datetime('now')",
    )
    .bind(media_id)
    .bind(position_secs)
    .bind(duration_secs)
    .bind(status)
    .bind(if favorite { 1 } else { 0 })
    .bind(if favorite { 1 } else { 0 })
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn delete_watch_row(pool: &SqlitePool, media_id: i64) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM watch_state WHERE media_id = ?")
        .bind(media_id)
        .execute(pool)
        .await?;
    Ok(())
}

fn in_progress_where() -> String {
    " WHERE media.available = 1 AND ws.status = 'watching' AND ws.duration_secs IS NOT NULL AND ws.position_secs > 0 AND ws.position_secs < ws.duration_secs * 0.95".to_string()
}

pub async fn fetch_in_progress(
    pool: &SqlitePool,
    is_container: bool,
    exclude_container_ids: &[i64],
) -> Result<Vec<MediaRow>, sqlx::Error> {
    let mut builder = QueryBuilder::new(format!(
        "SELECT {MEDIA_COLUMNS}{MEDIA_FROM}{}",
        in_progress_where()
    ));
    builder
        .push(" AND media.is_container = ")
        .push_bind(if is_container { 1 } else { 0 });
    apply_exclude_container_ids(&mut builder, exclude_container_ids);
    builder.push(" ORDER BY ws.updated_at DESC, media.id DESC");

    builder.build_query_as().fetch_all(pool).await
}

pub async fn fetch_latest_child_in_progress(
    pool: &SqlitePool,
    parent_id: i64,
    exclude_container_ids: &[i64],
) -> Result<Option<MediaRow>, sqlx::Error> {
    let mut builder = QueryBuilder::new(format!(
        "SELECT {MEDIA_COLUMNS}{MEDIA_FROM}{}",
        in_progress_where()
    ));
    builder.push(" AND media.parent_id = ").push_bind(parent_id);
    apply_exclude_container_ids(&mut builder, exclude_container_ids);
    builder.push(" ORDER BY ws.updated_at DESC, media.id DESC LIMIT 1");

    builder.build_query_as().fetch_optional(pool).await
}
