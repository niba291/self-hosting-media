use std::collections::HashMap;

use sqlx::{FromRow, QueryBuilder, SqlitePool};

use super::models::{MediaDetail, MediaSummary, WatchStateBody};

pub const MEDIA_COLUMNS: &str = "media.id, media.title, media.kind, media.year, media.nsfw, media.episode_number, media.parent_id, media.is_container, media.available, media.duration_secs, media.description, media.path, media.rating_url, media.size_bytes, media.updated_at, ws.position_secs AS watch_position_secs, ws.duration_secs AS watch_duration_secs, ws.status AS watch_status, ws.favorite AS watch_favorite, ws.updated_at AS watch_updated_at";

pub const MEDIA_FROM: &str = " FROM media LEFT JOIN watch_state ws ON ws.media_id = media.id";

#[derive(Debug, FromRow)]
pub struct MediaRow {
    pub id: i64,
    pub title: String,
    pub kind: String,
    pub year: Option<i64>,
    pub nsfw: i64,
    pub episode_number: Option<i64>,
    pub parent_id: Option<i64>,
    pub is_container: i64,
    pub available: i64,
    pub duration_secs: Option<f64>,
    pub description: Option<String>,
    pub path: String,
    pub rating_url: Option<String>,
    pub size_bytes: Option<i64>,
    pub updated_at: String,
    pub watch_position_secs: Option<f64>,
    pub watch_duration_secs: Option<f64>,
    pub watch_status: Option<String>,
    pub watch_favorite: Option<i64>,
    pub watch_updated_at: Option<String>,
}

impl MediaRow {
    pub fn to_summary(&self, tags: Vec<String>) -> MediaSummary {
        let is_container = self.is_container != 0;
        MediaSummary {
            id: self.id,
            title: self.title.clone(),
            kind: self.kind.clone(),
            year: self.year,
            nsfw: self.nsfw != 0,
            episode_number: self.episode_number,
            parent_id: self.parent_id,
            is_container,
            available: self.available != 0,
            duration_secs: self.duration_secs,
            thumbnail_url: if is_container {
                None
            } else {
                Some(format!("/api/media/{}/thumbnail", self.id))
            },
            tags,
            progress_pct: self.progress_pct(),
            watch_status: self.watch_status(),
        }
    }

    pub fn to_detail(&self, tags: Vec<String>, episodes: Vec<MediaSummary>) -> MediaDetail {
        let is_container = self.is_container != 0;
        MediaDetail {
            summary: self.to_summary(tags),
            description: self.description.clone(),
            path: self.path.clone(),
            rating_url: self.rating_url.clone(),
            banner_url: if is_container {
                None
            } else {
                Some(format!("/api/media/{}/banner", self.id))
            },
            size_bytes: self.size_bytes,
            watch_state: self.watch_state(),
            episodes,
        }
    }

    fn progress_pct(&self) -> f64 {
        let duration = self.watch_duration_secs.unwrap_or(0.0);
        if duration <= 0.0 {
            return 0.0;
        }
        let position = self.watch_position_secs.unwrap_or(0.0);
        let pct = (position / duration * 100.0).clamp(0.0, 100.0);
        (pct * 10.0).round() / 10.0
    }

    fn watch_status(&self) -> String {
        self.watch_status
            .clone()
            .unwrap_or_else(|| "none".to_string())
    }

    fn watch_state(&self) -> WatchStateBody {
        WatchStateBody {
            position_secs: self.watch_position_secs.unwrap_or(0.0),
            duration_secs: self.watch_duration_secs,
            status: self.watch_status(),
            favorite: self.watch_favorite.map(|value| value != 0).unwrap_or(false),
            updated_at: iso8601_utc(self.watch_updated_at.as_deref().unwrap_or(&self.updated_at)),
        }
    }
}

fn iso8601_utc(raw: &str) -> String {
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

pub async fn fetch_media_row(pool: &SqlitePool, id: i64) -> Result<Option<MediaRow>, sqlx::Error> {
    let sql = format!("SELECT {MEDIA_COLUMNS}{MEDIA_FROM} WHERE media.id = ?");
    sqlx::query_as::<_, MediaRow>(&sql)
        .bind(id)
        .fetch_optional(pool)
        .await
}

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

pub async fn fetch_episodes(
    pool: &SqlitePool,
    parent_id: i64,
) -> Result<Vec<MediaSummary>, sqlx::Error> {
    let sql = format!(
        "SELECT {MEDIA_COLUMNS}{MEDIA_FROM} WHERE media.parent_id = ? ORDER BY media.episode_number IS NULL ASC, media.episode_number ASC, media.id ASC"
    );
    let rows = sqlx::query_as::<_, MediaRow>(&sql)
        .bind(parent_id)
        .fetch_all(pool)
        .await?;

    let ids: Vec<i64> = rows.iter().map(|row| row.id).collect();
    let mut tags = load_tags_for(pool, &ids).await?;

    Ok(rows
        .into_iter()
        .map(|row| {
            let media_tags = tags.remove(&row.id).unwrap_or_default();
            row.to_summary(media_tags)
        })
        .collect())
}
