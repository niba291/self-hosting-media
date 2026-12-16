use std::collections::HashMap;

use sqlx::{QueryBuilder, SqlitePool};

use super::models::{MediaSummary, SeasonSummary};
use super::shared::{ContainerAggregate, MEDIA_COLUMNS, MEDIA_FROM, MediaRow, load_tags_for};

pub async fn fetch_media_row(pool: &SqlitePool, id: i64) -> Result<Option<MediaRow>, sqlx::Error> {
    let sql = format!("SELECT {MEDIA_COLUMNS}{MEDIA_FROM} WHERE media.id = ?");
    sqlx::query_as::<_, MediaRow>(&sql)
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn fetch_episodes(
    pool: &SqlitePool,
    parent_id: i64,
) -> Result<Vec<MediaSummary>, sqlx::Error> {
    let sql = format!(
        "SELECT {MEDIA_COLUMNS}{MEDIA_FROM} WHERE media.parent_id = ? ORDER BY COALESCE(media.season_number, 1) ASC, media.episode_number IS NULL ASC, CASE WHEN media.episode_number IS NULL THEN media.created_at END DESC, media.episode_number ASC, media.id ASC"
    );
    let rows = sqlx::query_as::<_, MediaRow>(&sql)
        .bind(parent_id)
        .fetch_all(pool)
        .await?;

    let ids: Vec<i64> = rows.iter().map(|row| row.id).collect();
    let container_ids: Vec<i64> = rows
        .iter()
        .filter(|row| row.is_container != 0)
        .map(|row| row.id)
        .collect();
    let aggregates = load_container_aggregates(pool, &container_ids).await?;
    let mut tags = load_tags_for(pool, &ids).await?;

    Ok(rows
        .into_iter()
        .map(|row| {
            let media_tags = tags.remove(&row.id).unwrap_or_default();
            row.to_summary(media_tags, aggregates.get(&row.id))
        })
        .collect())
}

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

pub async fn load_media_detail(
    pool: &SqlitePool,
    id: i64,
) -> Result<crate::modules::media::models::MediaDetail, crate::core::error::AppError> {
    let row = fetch_media_row(pool, id)
        .await?
        .ok_or_else(|| super::shared::not_found(id))?;
    let tags = super::shared::load_tags(pool, id).await?;
    let episodes = fetch_episodes(pool, id).await?;
    let aggregates = if row.is_container != 0 {
        load_container_aggregates(pool, &[id]).await?
    } else {
        HashMap::new()
    };
    let aggregate = aggregates.get(&id);
    let seasons = if row.is_container != 0 {
        fetch_seasons(pool, id, episodes.clone()).await?
    } else {
        Vec::new()
    };

    Ok(super::models::MediaDetail {
        summary: row.to_summary(tags, aggregate),
        path: row.path.clone(),
        rating_url: row.rating_url.clone(),
        banner_url: Some(format!("/api/media/{}/banner", row.id)),
        size_bytes: row.size_bytes,
        watch_state: row.watch_state(),
        episodes,
        seasons,
    })
}
