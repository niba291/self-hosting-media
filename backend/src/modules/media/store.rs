use std::collections::HashMap;

use sqlx::{FromRow, QueryBuilder, SqlitePool};

use super::models::{MediaDetail, MediaSummary, SeasonSummary, WatchStateBody};

pub const MEDIA_COLUMNS: &str = "media.id, media.title, media.kind, media.year, media.nsfw, media.episode_number, media.season_number, media.parent_id, parent.title AS parent_title, media.is_container, media.available, media.duration_secs, media.description, media.path, media.rating_url, media.size_bytes, media.updated_at, ws.position_secs AS watch_position_secs, ws.duration_secs AS watch_duration_secs, ws.status AS watch_status, ws.favorite AS watch_favorite, ws.updated_at AS watch_updated_at";

pub const MEDIA_FROM: &str = " FROM media LEFT JOIN media parent ON parent.id = media.parent_id LEFT JOIN watch_state ws ON ws.media_id = media.id";

#[derive(Debug, FromRow)]
pub struct MediaRow {
    pub id: i64,
    pub title: String,
    pub kind: String,
    pub year: Option<i64>,
    pub nsfw: i64,
    pub episode_number: Option<i64>,
    pub season_number: Option<i64>,
    pub parent_id: Option<i64>,
    pub parent_title: Option<String>,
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

/// Roll-up of a series/anime container over its episodes, used for the
/// library card (counts, availability, derived progress/status).
#[derive(Debug, Clone)]
pub struct ContainerAggregate {
    pub episode_count: i64,
    pub season_count: i64,
    pub available_episodes: i64,
    pub progress_pct: f64,
    pub watch_status: String,
}

impl MediaRow {
    pub fn to_summary(
        &self,
        tags: Vec<String>,
        aggregate: Option<&ContainerAggregate>,
    ) -> MediaSummary {
        let is_container = self.is_container != 0;
        let poster_url = Some(format!("/api/media/{}/thumbnail", self.id));
        let (available, episode_count, season_count, progress_pct, watch_status) = if is_container {
            let agg = aggregate.cloned().unwrap_or(ContainerAggregate {
                episode_count: 0,
                season_count: 0,
                available_episodes: 0,
                progress_pct: 0.0,
                watch_status: "none".to_string(),
            });
            // A container's own watch_state (manual visto/favorito) wins;
            // otherwise derive progress/status from its episodes.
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
            kind: self.kind.clone(),
            year: self.year,
            nsfw: self.nsfw != 0,
            episode_number: self.episode_number,
            season_number: self.season_number,
            parent_id: self.parent_id,
            parent_title: self.parent_title.clone(),
            is_container,
            available,
            duration_secs: self.duration_secs,
            description: self.description.clone(),
            thumbnail_url: poster_url.clone(),
            poster_url,
            backdrop_url: Some(format!("/api/media/{}/banner", self.id)),
            episode_count,
            season_count,
            tags,
            progress_pct,
            watch_status,
        }
    }

    pub fn to_detail(
        &self,
        tags: Vec<String>,
        episodes: Vec<MediaSummary>,
        seasons: Vec<SeasonSummary>,
        aggregate: Option<&ContainerAggregate>,
    ) -> MediaDetail {
        MediaDetail {
            summary: self.to_summary(tags, aggregate),
            path: self.path.clone(),
            rating_url: self.rating_url.clone(),
            banner_url: Some(format!("/api/media/{}/banner", self.id)),
            size_bytes: self.size_bytes,
            watch_state: self.watch_state(),
            episodes,
            seasons,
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
        "SELECT {MEDIA_COLUMNS}{MEDIA_FROM} WHERE media.parent_id = ? ORDER BY COALESCE(media.season_number, 1) ASC, media.episode_number IS NULL ASC, media.episode_number ASC, media.id ASC"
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
            row.to_summary(media_tags, None)
        })
        .collect())
}

/// Episode roll-ups for every container in `ids` (counts, availability and
/// mean per-episode progress). Containers without episodes still get a row
/// with zeroes so callers can distinguish "series" from "file".
pub async fn load_container_aggregates(
    pool: &SqlitePool,
    ids: &[i64],
) -> Result<HashMap<i64, ContainerAggregate>, sqlx::Error> {
    let mut aggregates: HashMap<i64, ContainerAccumulator> = HashMap::new();
    for id in ids {
        aggregates.insert(*id, ContainerAccumulator::default());
    }
    if ids.is_empty() {
        return Ok(HashMap::new());
    }

    let mut builder = QueryBuilder::new(
        "SELECT m.parent_id, m.season_number, m.available, m.duration_secs, \
         ws.position_secs, ws.duration_secs, ws.status \
         FROM media m LEFT JOIN watch_state ws ON ws.media_id = m.id \
         WHERE m.parent_id IN (",
    );
    {
        let mut separated = builder.separated(", ");
        for id in ids {
            separated.push_bind(*id);
        }
    }
    builder.push(")");

    let rows = builder
        .build_query_as::<(
            i64,
            Option<i64>,
            i64,
            Option<f64>,
            Option<f64>,
            Option<f64>,
            Option<String>,
        )>()
        .fetch_all(pool)
        .await?;

    for (parent_id, season, available, media_duration, position, watch_duration, status) in rows {
        let acc = aggregates.entry(parent_id).or_default();
        acc.episode_count += 1;
        acc.seasons.insert(season.unwrap_or(1));
        if available != 0 {
            acc.available_episodes += 1;
        }
        let duration = watch_duration
            .filter(|value| *value > 0.0)
            .or_else(|| media_duration.filter(|value| *value > 0.0));
        let pct = match (position, duration) {
            (Some(pos), Some(dur)) if pos > 0.0 => (pos / dur * 100.0).clamp(0.0, 100.0),
            _ => 0.0,
        };
        acc.progress_sum += pct;
        match status.as_deref() {
            Some("watching") => acc.any_watching = true,
            Some("watched") => acc.watched += 1,
            _ => {}
        }
    }

    Ok(aggregates
        .into_iter()
        .map(|(id, acc)| (id, acc.finish()))
        .collect())
}

#[derive(Debug, Default)]
struct ContainerAccumulator {
    episode_count: i64,
    seasons: std::collections::HashSet<i64>,
    available_episodes: i64,
    progress_sum: f64,
    any_watching: bool,
    watched: i64,
}

impl ContainerAccumulator {
    fn finish(self) -> ContainerAggregate {
        let progress_pct = if self.episode_count > 0 {
            let mean = self.progress_sum / self.episode_count as f64;
            (mean * 10.0).round() / 10.0
        } else {
            0.0
        };
        let watch_status = if self.any_watching {
            "watching".to_string()
        } else if self.episode_count > 0 && self.watched >= self.episode_count {
            "watched".to_string()
        } else if self.watched > 0 {
            "watching".to_string()
        } else {
            "none".to_string()
        };
        ContainerAggregate {
            episode_count: self.episode_count,
            season_count: self.seasons.len() as i64,
            available_episodes: self.available_episodes,
            progress_pct,
            watch_status,
        }
    }
}

/// Group already-fetched episodes by season (specials = 0 last), attaching
/// optional titles from the `seasons` table.
pub async fn fetch_seasons(
    pool: &SqlitePool,
    parent_id: i64,
    episodes: Vec<MediaSummary>,
) -> Result<Vec<SeasonSummary>, sqlx::Error> {
    if episodes.is_empty() {
        return Ok(Vec::new());
    }
    let titles: Vec<(i64, Option<String>)> =
        sqlx::query_as("SELECT season_number, title FROM seasons WHERE series_id = ?")
            .bind(parent_id)
            .fetch_all(pool)
            .await?;
    let title_map: HashMap<i64, Option<String>> = titles.into_iter().collect();

    let mut grouped: HashMap<i64, Vec<MediaSummary>> = HashMap::new();
    for episode in episodes {
        let season = episode.season_number.unwrap_or(1);
        grouped.entry(season).or_default().push(episode);
    }

    let mut season_numbers: Vec<i64> = grouped.keys().copied().collect();
    season_numbers.sort_by_key(|season| (*season == 0, *season));

    Ok(season_numbers
        .into_iter()
        .map(|season_number| {
            let title = title_map.get(&season_number).cloned().flatten();
            SeasonSummary {
                season_number,
                title,
                episodes: grouped.remove(&season_number).unwrap_or_default(),
            }
        })
        .collect())
}
