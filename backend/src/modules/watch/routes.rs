use axum::Json;
use axum::extract::{Path, State};
use serde_json::Value;

use crate::core::error::AppError;
use crate::state::AppState;

use super::body::{optional_favorite, optional_status, required_number};
use super::models::WatchStateBody;
use super::store::{self, WatchRow};
use crate::modules::media::shared::{bad_request, not_found, parse_id};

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

#[cfg(test)]
mod tests {
    use crate::modules::watch::store::WatchRow;

    use super::derive_put_status;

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
