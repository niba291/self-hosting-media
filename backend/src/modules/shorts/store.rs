use std::collections::HashMap;

use sqlx::{FromRow, QueryBuilder, SqlitePool};

use super::models::MediaSummary;

pub const MEDIA_COLUMNS: &str = "media.id, media.title, media.year, media.nsfw, media.episode_number, media.season_number, media.parent_id, parent.title AS parent_title, media.is_container, media.available, media.duration_secs, media.mtime, media.size_bytes, ws.position_secs AS watch_position_secs, ws.duration_secs AS watch_duration_secs, ws.status AS watch_status";

pub const MEDIA_FROM: &str = " FROM media LEFT JOIN media parent ON parent.id = media.parent_id LEFT JOIN watch_state ws ON ws.media_id = media.id";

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

    fn progress_pct(&self) -> f64 {
        let duration = self.watch_duration_secs.unwrap_or(0.0);
        if duration <= 0.0 {
            return 0.0;
        }
        let position = self.watch_position_secs.unwrap_or(0.0);
        let pct = (position / duration * 100.0).clamp(0.0, 100.0);
        (pct * 10.0).round() / 10.0
    }
}

pub fn apply_nsfw(builder: &mut QueryBuilder<'_, sqlx::Sqlite>, nsfw: NsfwFilter) {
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
