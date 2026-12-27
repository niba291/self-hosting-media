use serde::Serialize;
use sqlx::FromRow;

use super::params::iso8601_utc;

pub const MEDIA_COLUMNS: &str = "media.id, media.title, media.year, media.episode_number, media.season_number, media.parent_id, parent.title AS parent_title, media.is_container, media.available, media.duration_secs, media.description, media.links, media.path, media.size_bytes, media.mtime, media.updated_at, ws.position_secs AS watch_position_secs, ws.duration_secs AS watch_duration_secs, ws.status AS watch_status, ws.favorite AS watch_favorite, ws.updated_at AS watch_updated_at";

pub const MEDIA_FROM: &str = " FROM media LEFT JOIN media parent ON parent.id = media.parent_id LEFT JOIN watch_state ws ON ws.media_id = media.id";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaSummary {
    pub id: i64,
    pub title: String,
    pub year: Option<i64>,
    pub episode_number: Option<i64>,
    pub season_number: Option<i64>,
    pub parent_id: Option<i64>,
    pub parent_title: Option<String>,
    pub is_container: bool,
    pub available: bool,
    pub duration_secs: Option<f64>,
    pub description: Option<String>,
    pub links: Vec<String>,
    pub thumbnail_url: Option<String>,
    pub poster_url: Option<String>,
    pub backdrop_url: Option<String>,
    pub episode_count: Option<i64>,
    pub season_count: Option<i64>,
    pub tags: Vec<String>,
    pub progress_pct: f64,
    pub watch_status: String,
    pub favorite: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeasonSummary {
    pub season_number: i64,
    pub title: Option<String>,
    pub episodes: Vec<MediaSummary>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchStateBody {
    pub position_secs: f64,
    pub duration_secs: Option<f64>,
    pub status: String,
    pub favorite: bool,
    pub updated_at: String,
}

#[derive(Debug, Clone)]
pub struct ContainerAggregate {
    pub episode_count: i64,
    pub season_count: i64,
    pub available_episodes: i64,
    pub progress_pct: f64,
    pub watch_status: String,
}

#[derive(Debug, FromRow)]
pub struct MediaRow {
    pub id: i64,
    pub title: String,
    pub year: Option<i64>,
    pub episode_number: Option<i64>,
    pub season_number: Option<i64>,
    pub parent_id: Option<i64>,
    pub parent_title: Option<String>,
    pub is_container: i64,
    pub available: i64,
    pub duration_secs: Option<f64>,
    pub description: Option<String>,
    pub links: String,
    pub path: String,
    pub size_bytes: Option<i64>,
    pub mtime: Option<i64>,
    pub updated_at: String,
    pub watch_position_secs: Option<f64>,
    pub watch_duration_secs: Option<f64>,
    pub watch_status: Option<String>,
    pub watch_favorite: Option<i64>,
    pub watch_updated_at: Option<String>,
}

impl MediaRow {
    pub fn to_summary(
        &self,
        tags: Vec<String>,
        aggregate: Option<&ContainerAggregate>,
    ) -> MediaSummary {
        let is_container = self.is_container != 0;
        let updated_at: String = self
            .updated_at
            .chars()
            .filter(|c| c.is_ascii_digit())
            .collect();
        let version = format!(
            "{}-{}-{}",
            self.mtime.unwrap_or(0),
            self.size_bytes.unwrap_or(0),
            updated_at
        );
        let poster_url = Some(format!("/api/media/{}/thumbnail?v={version}", self.id));
        let (available, episode_count, season_count, progress_pct, watch_status) = if is_container {
            let agg = aggregate.cloned().unwrap_or(ContainerAggregate {
                episode_count: 0,
                season_count: 0,
                available_episodes: 0,
                progress_pct: 0.0,
                watch_status: "none".to_string(),
            });
            let own_status = self.watch_status();
            (
                if agg.episode_count > 0 {
                    agg.available_episodes > 0
                } else {
                    self.available != 0
                },
                Some(agg.episode_count),
                Some(agg.season_count),
                if self.watch_duration_secs.is_some_and(|d| d > 0.0) {
                    self.progress_pct()
                } else {
                    agg.progress_pct
                },
                if own_status != "none" {
                    own_status
                } else {
                    agg.watch_status
                },
            )
        } else {
            (
                self.available != 0,
                None,
                None,
                self.progress_pct(),
                self.watch_status(),
            )
        };
        MediaSummary {
            id: self.id,
            title: self.title.clone(),
            year: self.year,
            episode_number: self.episode_number,
            season_number: self.season_number,
            parent_id: self.parent_id,
            parent_title: self.parent_title.clone(),
            is_container,
            available,
            duration_secs: self.duration_secs,
            description: self.description.clone(),
            links: serde_json::from_str(&self.links).unwrap_or_default(),
            thumbnail_url: poster_url.clone(),
            poster_url,
            backdrop_url: Some(format!("/api/media/{}/banner?v={version}", self.id)),
            episode_count,
            season_count,
            tags,
            progress_pct,
            watch_status,
            favorite: self.watch_favorite.map(|value| value != 0).unwrap_or(false),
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

    pub fn watch_status(&self) -> String {
        self.watch_status
            .clone()
            .unwrap_or_else(|| "none".to_string())
    }

    pub fn watch_state(&self) -> WatchStateBody {
        WatchStateBody {
            position_secs: self.watch_position_secs.unwrap_or(0.0),
            duration_secs: self.watch_duration_secs,
            status: self.watch_status(),
            favorite: self.watch_favorite.map(|value| value != 0).unwrap_or(false),
            updated_at: iso8601_utc(self.watch_updated_at.as_deref().unwrap_or(&self.updated_at)),
        }
    }
}
