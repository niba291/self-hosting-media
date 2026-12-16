mod cache;
mod generate;
mod resolve;
#[cfg(test)]
mod tests;

use std::path::Path;
use std::time::UNIX_EPOCH;

use axum::Router;
use axum::body::Body;
use axum::extract::{Path as AxumPath, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::Response;
use axum::routing::get;
use serde::Deserialize;
use tokio_util::io::ReaderStream;

use crate::core::error::AppError;
use crate::state::AppState;

const BANNER_WIDTH: u32 = 1280;
const BANNER_HEIGHT: u32 = 720;
const THUMB_WIDTH_MIN: u32 = 64;
const THUMB_WIDTH_MAX: u32 = 1024;
const IMAGE_CACHE_CONTROL: &str = "public, max-age=300, must-revalidate";
const POSTER_FILES: &[&str] = &[
    "poster.jpg",
    "poster.jpeg",
    "poster.png",
    "poster.webp",
    "cover.jpg",
    "cover.jpeg",
    "cover.png",
    "cover.webp",
    "folder.jpg",
    "folder.jpeg",
    "folder.png",
    "folder.webp",
];
const BANNER_FILES: &[&str] = &[
    "banner.jpg",
    "banner.jpeg",
    "banner.png",
    "banner.webp",
    "backdrop.jpg",
    "backdrop.jpeg",
    "backdrop.png",
    "backdrop.webp",
];
const VIDEO_EXTENSIONS: &[&str] = &["mp4", "mkv", "webm", "mov", "avi", "m4v", "ogv", "ts"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Variant {
    Thumbnail,
    Banner,
}

impl Variant {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::Thumbnail => "thumbnail",
            Self::Banner => "banner",
        }
    }
}

#[derive(Deserialize)]
struct WidthQuery {
    w: Option<String>,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/{id}/thumbnail", get(thumbnail))
        .route("/{id}/banner", get(banner))
}

pub async fn clear_cache(state: &AppState) -> std::io::Result<()> {
    let dir = &state.config().thumb_cache_dir;
    let mut entries = match tokio::fs::read_dir(dir).await {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    while let Some(entry) = entries.next_entry().await? {
        let path = entry.path();
        if entry.file_type().await?.is_dir() {
            tokio::fs::remove_dir_all(path).await?;
        } else {
            tokio::fs::remove_file(path).await?;
        }
    }
    Ok(())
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

async fn explicit_artwork_response(
    state: &AppState,
    relative: &str,
    headers: &HeaderMap,
) -> Result<Option<Response>, AppError> {
    let root = resolve::base_dir(state).await?;
    let candidate = root.join(relative);
    let canonical = match tokio::fs::canonicalize(&candidate).await {
        Ok(path) => path,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Ok(None),
    };
    let metadata = match tokio::fs::metadata(&canonical).await {
        Ok(metadata) => metadata,
        Err(_) => return Ok(None),
    };
    if !metadata.is_file() || metadata.len() == 0 {
        return Ok(None);
    }
    artwork_response(&canonical, &metadata, headers)
        .await
        .map(Some)
}

async fn sidecar_response(
    _state: &AppState,
    dir: &Path,
    variant: Variant,
    headers: &HeaderMap,
) -> Result<Option<Response>, AppError> {
    let names: &[&str] = match variant {
        Variant::Thumbnail => POSTER_FILES,
        Variant::Banner => BANNER_FILES,
    };
    for name in names {
        let candidate = dir.join(name);
        let Ok(metadata) = tokio::fs::metadata(&candidate).await else {
            continue;
        };
        if !metadata.is_file() || metadata.len() == 0 {
            continue;
        }
        let canonical = tokio::fs::canonicalize(&candidate)
            .await
            .map_err(|err| AppError::Internal(format!("failed to resolve artwork: {err}")))?;
        return artwork_response(&canonical, &metadata, headers)
            .await
            .map(Some);
    }
    Ok(None)
}

async fn artwork_response(
    canonical: &Path,
    metadata: &std::fs::Metadata,
    headers: &HeaderMap,
) -> Result<Response, AppError> {
    let modified_nanos = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let etag = cache::file_etag(canonical, modified_nanos, metadata.len());
    let if_none_match = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|value| value.to_str().ok());
    let content_type = sidecar_content_type(canonical);
    image_response(canonical, &etag, if_none_match, content_type).await
}

fn sidecar_content_type(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| extension.to_ascii_lowercase())
        .as_deref()
    {
        Some("png") => "image/png",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        _ => "image/jpeg",
    }
}

async fn image_response(
    path: &Path,
    etag: &str,
    if_none_match: Option<&str>,
    content_type: &'static str,
) -> Result<Response, AppError> {
    if if_none_match.is_some_and(|value| if_none_match_matches(value, etag)) {
        let mut response = Response::new(Body::empty());
        *response.status_mut() = StatusCode::NOT_MODIFIED;
        set_image_headers(response.headers_mut(), etag, content_type)?;
        return Ok(response);
    }

    let file = tokio::fs::File::open(path)
        .await
        .map_err(|err| AppError::Internal(format!("failed to open thumbnail: {err}")))?;
    let length = file
        .metadata()
        .await
        .map_err(|err| AppError::Internal(format!("failed to stat thumbnail: {err}")))?
        .len();

    let mut response = Response::new(Body::from_stream(ReaderStream::new(file)));
    set_image_headers(response.headers_mut(), etag, content_type)?;
    response.headers_mut().insert(
        header::CONTENT_LENGTH,
        HeaderValue::from_str(&length.to_string())
            .map_err(|_| AppError::Internal("invalid content length header".to_string()))?,
    );

    Ok(response)
}

fn set_image_headers(
    headers: &mut HeaderMap,
    etag: &str,
    content_type: &'static str,
) -> Result<(), AppError> {
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static(IMAGE_CACHE_CONTROL),
    );
    headers.insert(
        header::ETAG,
        HeaderValue::from_str(etag)
            .map_err(|_| AppError::Internal("invalid etag header".to_string()))?,
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );

    Ok(())
}

fn parse_id(raw: &str) -> Result<i64, AppError> {
    raw.parse::<i64>()
        .map_err(|_| AppError::BadRequest(format!("invalid media id: {raw}")))
}

fn parse_width(raw: Option<&str>, default: u32) -> Result<u32, AppError> {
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

pub(super) fn if_none_match_matches(value: &str, etag: &str) -> bool {
    let etag = etag.strip_prefix("W/").unwrap_or(etag);
    value.split(',').map(str::trim).any(|candidate| {
        if candidate == "*" {
            return true;
        }
        candidate.strip_prefix("W/").unwrap_or(candidate) == etag
    })
}
