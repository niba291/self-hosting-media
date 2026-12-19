use std::path::Path;

use axum::Router;
use axum::extract::{Path as AxumPath, Query, State};
use axum::http::{HeaderMap, header};
use axum::response::Response;
use axum::routing::get;

use crate::core::VIDEO_EXTENSIONS;
use crate::core::error::AppError;
use crate::modules::media::shared::parse_id;
use crate::state::AppState;

use super::artwork::{explicit_artwork_response, sidecar_response};
use super::cache;
use super::models::{BANNER_WIDTH, THUMB_WIDTH_MAX, THUMB_WIDTH_MIN, Variant, WidthQuery};
use super::resolve;
use super::response::image_response;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/{id}/thumbnail", get(thumbnail))
        .route("/{id}/banner", get(banner))
}

async fn thumbnail(
    State(state): State<AppState>,
    AxumPath(raw_id): AxumPath<String>,
    Query(query): Query<WidthQuery>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    let width = parse_width(query.w.as_deref(), state.config().thumb_width)?;
    serve(&state, &raw_id, Variant::Thumbnail, width, &headers).await
}

async fn banner(
    State(state): State<AppState>,
    AxumPath(raw_id): AxumPath<String>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    serve(&state, &raw_id, Variant::Banner, BANNER_WIDTH, &headers).await
}

async fn serve(
    state: &AppState,
    raw_id: &str,
    variant: Variant,
    width: u32,
    headers: &HeaderMap,
) -> Result<Response, AppError> {
    let id = parse_id(raw_id)?;
    let row = sqlx::query_as::<_, (String, Option<String>, Option<String>, i64, i64)>(
        "SELECT path, thumbnail_path, banner_path, available, is_container FROM media WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(state.pool())
    .await?;

    let Some((path, thumbnail_path, banner_path, available, is_container)) = row else {
        return Err(AppError::NotFound(format!("media {id} not found")));
    };
    if available == 0 {
        return Err(AppError::NotFound(format!("media {id} is unavailable")));
    }

    let explicit_artwork = match variant {
        Variant::Thumbnail => thumbnail_path,
        Variant::Banner => banner_path,
    };
    if let Some(relative) = explicit_artwork
        && let Some(response) = explicit_artwork_response(state, &relative, headers).await?
    {
        return Ok(response);
    }

    if is_container != 0 {
        let root = resolve::base_dir(state).await?;
        let dir_candidate = root.join(&path);
        if let Ok(dir) = tokio::fs::canonicalize(&dir_candidate).await
            && let Some(response) = sidecar_response(state, &dir, variant, headers).await?
        {
            return Ok(response);
        }
        let direct_ids: Vec<i64> = sqlx::query_scalar(
            "SELECT id FROM media WHERE parent_id = ? AND available = 1 AND is_container = 0 \
             ORDER BY CASE WHEN COALESCE(season_number, 1) = 0 THEN 1 ELSE 0 END, \
             COALESCE(season_number, 1) ASC, episode_number IS NULL ASC, \
             episode_number ASC, id ASC LIMIT 4",
        )
        .bind(id)
        .fetch_all(state.pool())
        .await?;
        let descendant_ids: Vec<i64> = sqlx::query_scalar(
            "WITH RECURSIVE descendants(id) AS (\
             SELECT id FROM media WHERE parent_id = ? \
             UNION ALL \
             SELECT m.id FROM media m JOIN descendants d ON m.parent_id = d.id) \
             SELECT m.id FROM media m JOIN descendants d ON d.id = m.id \
             WHERE m.is_container = 0 AND m.available = 1 \
             ORDER BY CASE WHEN COALESCE(m.season_number, 1) = 0 THEN 1 ELSE 0 END, \
             COALESCE(m.season_number, 1) ASC, m.episode_number IS NULL ASC, \
             m.episode_number ASC, m.id ASC LIMIT 8",
        )
        .bind(id)
        .fetch_all(state.pool())
        .await?;

        let mut candidates: Vec<i64> = Vec::new();
        for candidate in direct_ids.into_iter().chain(descendant_ids) {
            if !candidates.contains(&candidate) {
                candidates.push(candidate);
            }
        }

        let mut last_error: Option<AppError> = None;
        for candidate_id in candidates {
            let source = match resolve::resolve(state, candidate_id).await {
                Ok(source) => source,
                Err(error) => {
                    last_error = Some(error);
                    continue;
                }
            };
            match serve_source(state, &source, variant, width, headers, id).await {
                Ok(response) => return Ok(response),
                Err(error) => last_error = Some(error),
            }
        }
        return Err(last_error.unwrap_or_else(|| {
            AppError::NotFound(format!("media {id} has no {}", variant.as_str()))
        }));
    }

    let source = resolve::resolve(state, id).await?;
    serve_source(state, &source, variant, width, headers, id).await
}

async fn serve_source(
    state: &AppState,
    source: &resolve::MediaSource,
    variant: Variant,
    width: u32,
    headers: &HeaderMap,
    id: i64,
) -> Result<Response, AppError> {
    if let Some(parent) = source.path.parent()
        && let Some(response) = sidecar_response(state, parent, variant, headers).await?
    {
        return Ok(response);
    }
    if !is_video(&source.path) {
        return Err(AppError::NotFound(format!(
            "media {id} has no {}",
            variant.as_str()
        )));
    }

    let cached = cache::get_or_generate(state, source, variant, width).await?;
    let if_none_match = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|value| value.to_str().ok());

    image_response(&cached.path, &cached.etag, if_none_match, "image/jpeg").await
}

pub(crate) fn parse_width(raw: Option<&str>, default: u32) -> Result<u32, AppError> {
    let Some(raw) = raw else {
        return Ok(default);
    };
    let width = raw
        .trim()
        .parse::<u32>()
        .map_err(|_| AppError::BadRequest(format!("invalid `w` query parameter: {raw}")))?;
    if !(THUMB_WIDTH_MIN..=THUMB_WIDTH_MAX).contains(&width) {
        return Err(AppError::BadRequest(format!(
            "invalid `w` query parameter: {width} (expected {THUMB_WIDTH_MIN}..{THUMB_WIDTH_MAX})"
        )));
    }

    Ok(width)
}

fn is_video(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            VIDEO_EXTENSIONS
                .iter()
                .any(|candidate| candidate.eq_ignore_ascii_case(extension))
        })
}
