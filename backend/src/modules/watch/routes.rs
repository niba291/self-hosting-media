use std::collections::HashSet;

use axum::Json;
use axum::extract::{Path, Query, State};
use serde_json::Value;

use crate::core::error::AppError;
use crate::state::AppState;

use super::models::{ContinueItem, ContinueResponse, WatchStateBody};
use super::store::{self, NsfwFilter, WatchRow};

const DEFAULT_LIMIT: i64 = 20;
const MAX_LIMIT: i64 = 50;
const MIN_POSITION_SECS: f64 = 5.0;
const WATCHED_FRACTION: f64 = 0.95;

pub async fn put_watch_state(
    State(state): State<AppState>,
    Path(raw_id): Path<String>,
    Json(body): Json<Value>,
) -> Result<Json<WatchStateBody>, AppError> {
    let id = parse_id(&raw_id)?;
    let object = body
        .as_object()
        .ok_or_else(|| bad_request("body must be a JSON object"))?;
    let position_secs = required_number(object, "positionSecs")?;
    let duration_secs = required_number(object, "durationSecs")?;
    if position_secs < 0.0 {
        return Err(bad_request("positionSecs must not be negative"));
    }
    if duration_secs <= 0.0 {
        return Err(bad_request("durationSecs must be greater than 0"));
    }

    let pool = state.pool();
    let media_updated_at = store::fetch_media_updated_at(pool, id)
        .await?
        .ok_or_else(|| not_found(id))?;
    let existing = store::fetch_watch_row(pool, id).await?;

    if position_secs < MIN_POSITION_SECS {
        return Ok(Json(match &existing {
            Some(row) => row.to_body(),
            None => store::default_watch_body(&media_updated_at),
        }));
    }

    let status = derive_put_status(position_secs, duration_secs, existing.as_ref());
    let favorite = existing.as_ref().is_some_and(|row| row.favorite != 0);
    store::upsert_watch_row(
        pool,
        id,
        position_secs,
        Some(duration_secs),
        status,
        favorite,
    )
    .await?;

    let row = store::fetch_watch_row(pool, id)
        .await?
        .ok_or_else(|| AppError::Internal("watch state missing after upsert".to_string()))?;
    Ok(Json(row.to_body()))
}

pub async fn patch_watch_state(
    State(state): State<AppState>,
    Path(raw_id): Path<String>,
    Json(body): Json<Value>,
) -> Result<Json<WatchStateBody>, AppError> {
    let id = parse_id(&raw_id)?;
    let object = body
        .as_object()
        .ok_or_else(|| bad_request("body must be a JSON object"))?;
    let requested_status = optional_status(object)?;
    let requested_favorite = optional_favorite(object)?;

    let pool = state.pool();
    let media_updated_at = store::fetch_media_updated_at(pool, id)
        .await?
        .ok_or_else(|| not_found(id))?;
    let existing = store::fetch_watch_row(pool, id).await?;

    if requested_status.as_deref() == Some("none") && requested_favorite != Some(true) {
        store::delete_watch_row(pool, id).await?;
        return Ok(Json(store::default_watch_body(&media_updated_at)));
    }

    if requested_status.is_none() && requested_favorite.is_none() {
        return Ok(Json(match &existing {
            Some(row) => row.to_body(),
            None => store::default_watch_body(&media_updated_at),
        }));
    }

    let resets_progress =
        requested_status.as_deref() == Some("none") && requested_favorite == Some(true);
    let (position_secs, duration_secs) = if resets_progress {
        (0.0, None)
    } else {
        match &existing {
            Some(row) => (row.position_secs, row.duration_secs),
            None => (0.0, None),
        }
    };
    let status = match &requested_status {
        Some(value) => value.clone(),
        None => existing
            .as_ref()
            .map(|row| row.status.clone())
            .unwrap_or_else(|| "none".to_string()),
    };
    let favorite = match requested_favorite {
        Some(value) => value,
        None => existing.as_ref().is_some_and(|row| row.favorite != 0),
    };

    store::upsert_watch_row(pool, id, position_secs, duration_secs, &status, favorite).await?;

    let row = store::fetch_watch_row(pool, id)
        .await?
        .ok_or_else(|| AppError::Internal("watch state missing after upsert".to_string()))?;
    Ok(Json(row.to_body()))
}

pub async fn continue_watching(
    State(state): State<AppState>,
    Query(params): Query<Vec<(String, String)>>,
) -> Result<Json<ContinueResponse>, AppError> {
    let (limit, nsfw) = parse_continue_query(&params)?;
    let pool = state.pool();

    let mut candidates = store::fetch_in_progress(pool, false, nsfw).await?;
    let containers = store::fetch_in_progress(pool, true, nsfw).await?;
    for container in &containers {
        if let Some(child) = store::fetch_latest_child_in_progress(pool, container.id, nsfw).await?
        {
            candidates.push(child);
        }
    }

    candidates.sort_by(compare_candidates);
    let mut seen: HashSet<i64> = HashSet::new();
    candidates.retain(|row| seen.insert(row.id));
    candidates.truncate(limit.max(0) as usize);

    let ids: Vec<i64> = candidates.iter().map(|row| row.id).collect();
    let mut tags = store::load_tags_for(pool, &ids).await?;

    let items: Vec<ContinueItem> = candidates
        .into_iter()
        .map(|row| {
            let media_tags = tags.remove(&row.id).unwrap_or_default();
            let updated_at = row
                .watch_updated_at
                .clone()
                .map(|value| store::iso8601_utc(&value))
                .unwrap_or_default();
            ContinueItem {
                media: row.to_summary(media_tags),
                position_secs: row.watch_position_secs.unwrap_or(0.0),
                duration_secs: row.watch_duration_secs.unwrap_or(0.0),
                progress_pct: row.progress_pct(),
                updated_at,
            }
        })
        .collect();

    Ok(Json(ContinueResponse { items }))
}

fn compare_candidates(left: &store::MediaRow, right: &store::MediaRow) -> std::cmp::Ordering {
    right
        .watch_updated_at
        .clone()
        .unwrap_or_default()
        .cmp(&left.watch_updated_at.clone().unwrap_or_default())
        .then_with(|| right.id.cmp(&left.id))
}

fn derive_put_status(
    position_secs: f64,
    duration_secs: f64,
    existing: Option<&WatchRow>,
) -> &'static str {
    if position_secs >= WATCHED_FRACTION * duration_secs
        || existing.is_some_and(|row| row.status == "watched")
    {
        "watched"
    } else {
        "watching"
    }
}

fn parse_continue_query(params: &[(String, String)]) -> Result<(i64, NsfwFilter), AppError> {
    let mut limit = DEFAULT_LIMIT;
    let mut nsfw = NsfwFilter::Exclude;

    for (key, value) in params {
        match key.as_str() {
            "limit" => {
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
            "nsfw" => {
                nsfw = parse_nsfw(value)?;
            }
            _ => {}
        }
    }

    Ok((limit, nsfw))
}

fn parse_nsfw(value: &str) -> Result<NsfwFilter, AppError> {
    match value.trim() {
        "include" => Ok(NsfwFilter::Include),
        "only" => Ok(NsfwFilter::Only),
        "exclude" => Ok(NsfwFilter::Exclude),
        other => Err(bad_request(format!("invalid nsfw {other:?}"))),
    }
}

fn required_number(object: &serde_json::Map<String, Value>, name: &str) -> Result<f64, AppError> {
    match object.get(name) {
        Some(Value::Number(number)) => number
            .as_f64()
            .filter(|value| value.is_finite())
            .ok_or_else(|| bad_request(format!("{name} must be a finite number"))),
        Some(_) => Err(bad_request(format!("{name} must be a number"))),
        None => Err(bad_request(format!("{name} is required"))),
    }
}

fn optional_status(object: &serde_json::Map<String, Value>) -> Result<Option<String>, AppError> {
    match object.get("status") {
        None => Ok(None),
        Some(Value::String(value)) => match value.trim() {
            "none" | "watching" | "watched" | "dropped" => Ok(Some(value.trim().to_string())),
            other => Err(bad_request(format!("invalid status {other:?}"))),
        },
        Some(_) => Err(bad_request("status must be a string")),
    }
}

fn optional_favorite(object: &serde_json::Map<String, Value>) -> Result<Option<bool>, AppError> {
    match object.get("favorite") {
        None => Ok(None),
        Some(Value::Bool(value)) => Ok(Some(*value)),
        Some(_) => Err(bad_request("favorite must be a boolean")),
    }
}

fn parse_id(raw_id: &str) -> Result<i64, AppError> {
    raw_id
        .parse::<i64>()
        .map_err(|_| bad_request(format!("invalid media id {raw_id:?}")))
}

fn not_found(id: i64) -> AppError {
    AppError::NotFound(format!("media {id} not found"))
}

fn bad_request(message: impl Into<String>) -> AppError {
    AppError::BadRequest(message.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::watch::store::WatchRow;

    fn existing(status: &str) -> WatchRow {
        WatchRow {
            position_secs: 0.0,
            duration_secs: None,
            status: status.to_string(),
            favorite: 0,
            updated_at: "2024-01-01 00:00:00".to_string(),
        }
    }

    #[test]
    fn put_status_thresholds() {
        assert_eq!(derive_put_status(500.0, 1000.0, None), "watching");
        assert_eq!(derive_put_status(10.0, 1000.0, None), "watching");
        assert_eq!(derive_put_status(949.0, 1000.0, None), "watching");
        assert_eq!(derive_put_status(950.0, 1000.0, None), "watched");
        assert_eq!(derive_put_status(960.0, 1000.0, None), "watched");
    }

    #[test]
    fn put_status_never_downgrades_watched() {
        let watched = existing("watched");
        assert_eq!(derive_put_status(10.0, 1000.0, Some(&watched)), "watched");
        let watching = existing("watching");
        assert_eq!(derive_put_status(10.0, 1000.0, Some(&watching)), "watching");
    }
}
