use std::path::Path;
use std::time::UNIX_EPOCH;

use axum::http::{HeaderMap, header};
use axum::response::Response;

use crate::core::error::AppError;
use crate::state::AppState;

use super::cache;
use super::models::{BANNER_FILES, POSTER_FILES, Variant};
use super::resolve;
use super::response::image_response;

pub(super) async fn explicit_artwork_response(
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

pub(super) async fn sidecar_response(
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
