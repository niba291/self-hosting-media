use std::collections::HashSet;

use axum::Json;
use axum::extract::{Query, State};

use crate::core::error::AppError;
use crate::modules::media::shared::{
    MediaRow, bad_request, expand_excluded_container_ids, iso8601_utc, load_tags_for,
    parse_excluded_container_ids,
};
use crate::state::AppState;

use super::models::{ContinueItem, ContinueResponse};
use super::store;

const DEFAULT_LIMIT: i64 = 20;
const MAX_LIMIT: i64 = 50;

pub async fn continue_watching(
    State(state): State<AppState>,
    Query(params): Query<Vec<(String, String)>>,
) -> Result<Json<ContinueResponse>, AppError> {
    let (limit, requested_exclude_container_ids) = parse_continue_query(&params)?;
    let pool = state.pool();
    let exclude_container_ids =
        expand_excluded_container_ids(pool, &requested_exclude_container_ids).await?;

    let mut candidates = store::fetch_in_progress(pool, false, &exclude_container_ids).await?;
    let containers = store::fetch_in_progress(pool, true, &exclude_container_ids).await?;
    for container in &containers {
        if let Some(child) =
            store::fetch_latest_child_in_progress(pool, container.id, &exclude_container_ids)
                .await?
        {
            candidates.push(child);
        }
    }

    candidates.sort_by(compare_candidates);
    let mut seen: HashSet<i64> = HashSet::new();
    candidates.retain(|row| seen.insert(row.id));
    candidates.truncate(limit.max(0) as usize);

    let ids: Vec<i64> = candidates.iter().map(|row| row.id).collect();
    let mut tags = load_tags_for(pool, &ids).await?;

    let items: Vec<ContinueItem> = candidates
        .into_iter()
        .map(|row| {
            let media_tags = tags.remove(&row.id).unwrap_or_default();
            let updated_at = row
                .watch_updated_at
                .clone()
                .map(|value| iso8601_utc(&value))
                .unwrap_or_default();
            ContinueItem {
                media: row.to_summary(media_tags, None),
                position_secs: row.watch_position_secs.unwrap_or(0.0),
                duration_secs: row.watch_duration_secs.unwrap_or(0.0),
                progress_pct: row.progress_pct(),
                updated_at,
            }
        })
        .collect();

    Ok(Json(ContinueResponse { items }))
}

fn compare_candidates(left: &MediaRow, right: &MediaRow) -> std::cmp::Ordering {
    right
        .watch_updated_at
        .clone()
        .unwrap_or_default()
        .cmp(&left.watch_updated_at.clone().unwrap_or_default())
        .then_with(|| right.id.cmp(&left.id))
}

fn parse_continue_query(params: &[(String, String)]) -> Result<(i64, Vec<i64>), AppError> {
    let mut limit = DEFAULT_LIMIT;

    for (key, value) in params {
        if key == "limit" {
            let parsed = value
                .trim()
                .parse::<i64>()
                .map_err(|_| bad_request(format!("invalid number for limit: {value:?}")))?;
            if !(1..=MAX_LIMIT).contains(&parsed) {
                return Err(bad_request(format!(
                    "limit must be between 1 and {MAX_LIMIT}"
                )));
            }
            limit = parsed;
        }
    }

    Ok((limit, parse_excluded_container_ids(params)?))
}
