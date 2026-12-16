use std::collections::HashMap;

use sqlx::{FromRow, QueryBuilder, Sqlite, SqlitePool};

use super::models::{MediaSummary, WatchStateBody};

pub const MEDIA_COLUMNS: &str = "media.id, media.title, media.year, media.nsfw, media.episode_number, media.season_number, media.parent_id, parent.title AS parent_title, media.is_container, media.available, media.duration_secs, media.mtime, media.size_bytes, ws.position_secs AS watch_position_secs, ws.duration_secs AS watch_duration_secs, ws.status AS watch_status, ws.updated_at AS watch_updated_at";

pub const MEDIA_FROM: &str = " FROM media LEFT JOIN media parent ON parent.id = media.parent_id";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NsfwFilter {
    Include,
    Only,
    Exclude,
}

#[derive(Debug, FromRow)]
pub struct MediaRow {
    pub id: i64,
    pub title: String,
    pub year: Option<i64>,
    pub nsfw: i64,
    pub episode_number: Option<i64>,
    pub season_number: Option<i64>,
    pub parent_id: Option<i64>,
    pub parent_title: Option<String>,
    pub is_container: i64,
    pub available: i64,
    pub duration_secs: Option<f64>,
    pub mtime: Option<i64>,
    pub size_bytes: Option<i64>,
    pub watch_position_secs: Option<f64>,
    pub watch_duration_secs: Option<f64>,
    pub watch_status: Option<String>,
    pub watch_updated_at: Option<String>,
}

impl MediaRow {
    pub fn to_summary(&self, tags: Vec<String>) -> MediaSummary {
        let is_container = self.is_container != 0;
        let version = format!(
            "{}-{}",
            self.mtime.unwrap_or(0),
            self.size_bytes.unwrap_or(0)
        );
        MediaSummary {
            id: self.id,
            title: self.title.clone(),
            year: self.year,
            nsfw: self.nsfw != 0,
            episode_number: self.episode_number,
            season_number: self.season_number,
            parent_id: self.parent_id,
            parent_title: self.parent_title.clone(),
            is_container,
            available: self.available != 0,
            duration_secs: self.duration_secs,
            thumbnail_url: Some(format!("/api/media/{}/thumbnail?v={version}", self.id)),
            poster_url: Some(format!("/api/media/{}/thumbnail?v={version}", self.id)),
            backdrop_url: Some(format!("/api/media/{}/banner?v={version}", self.id)),
            episode_count: None,
            season_count: None,
            tags,
            progress_pct: self.progress_pct(),
            watch_status: self
                .watch_status
                .clone()
                .unwrap_or_else(|| "none".to_string()),
        }
    }

    pub fn progress_pct(&self) -> f64 {
        let duration = self.watch_duration_secs.unwrap_or(0.0);
        if duration <= 0.0 {
            return 0.0;
        }
        let position = self.watch_position_secs.unwrap_or(0.0);
        let pct = (position / duration * 100.0).clamp(0.0, 100.0);
        (pct * 10.0).round() / 10.0
    }
}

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

pub fn iso8601_utc(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(separated) = trimmed.split_once(' ') {
        format!("{}T{}Z", separated.0, separated.1)
    } else if trimmed.ends_with('Z') {
        trimmed.to_string()
    } else if trimmed.contains('T') {
        format!("{trimmed}Z")
    } else {
        trimmed.to_string()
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
        "INSERT INTO watch_state (media_id, position_secs, duration_secs, status, favorite, updated_at) VALUES (?, ?, ?, ?, ?, datetime('now')) ON CONFLICT(media_id) DO UPDATE SET position_secs = excluded.position_secs, duration_secs = excluded.duration_secs, status = excluded.status, favorite = excluded.favorite, updated_at = datetime('now')",
    )
    .bind(media_id)
    .bind(position_secs)
    .bind(duration_secs)
    .bind(status)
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

fn apply_nsfw(builder: &mut QueryBuilder<'_, Sqlite>, nsfw: NsfwFilter) {
    match nsfw {
        NsfwFilter::Exclude => {
            builder.push(" AND media.nsfw = 0");
        }
        NsfwFilter::Only => {
            builder.push(" AND media.nsfw = 1");
        }
        NsfwFilter::Include => {}
    }
}

fn in_progress_where() -> String {
    " WHERE media.available = 1 AND ws.status = 'watching' AND ws.duration_secs IS NOT NULL AND ws.position_secs > 0 AND ws.position_secs < ws.duration_secs * 0.95".to_string()
}

pub async fn fetch_in_progress(
    pool: &SqlitePool,
    is_container: bool,
    nsfw: NsfwFilter,
) -> Result<Vec<MediaRow>, sqlx::Error> {
    let mut builder = QueryBuilder::new(format!(
        "SELECT {MEDIA_COLUMNS}{MEDIA_FROM} JOIN watch_state ws ON ws.media_id = media.id{}",
        in_progress_where()
    ));
    builder
        .push(" AND media.is_container = ")
        .push_bind(if is_container { 1 } else { 0 });
    apply_nsfw(&mut builder, nsfw);
    builder.push(" ORDER BY ws.updated_at DESC, media.id DESC");

    builder.build_query_as().fetch_all(pool).await
}

pub async fn fetch_latest_child_in_progress(
    pool: &SqlitePool,
    parent_id: i64,
    nsfw: NsfwFilter,
) -> Result<Option<MediaRow>, sqlx::Error> {
    let mut builder = QueryBuilder::new(format!(
        "SELECT {MEDIA_COLUMNS}{MEDIA_FROM} JOIN watch_state ws ON ws.media_id = media.id{}",
        in_progress_where()
    ));
    builder.push(" AND media.parent_id = ").push_bind(parent_id);
    apply_nsfw(&mut builder, nsfw);
    builder.push(" ORDER BY ws.updated_at DESC, media.id DESC LIMIT 1");

    builder.build_query_as().fetch_optional(pool).await
}
