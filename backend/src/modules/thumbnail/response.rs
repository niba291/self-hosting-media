use std::path::Path;

use axum::body::Body;
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::Response;
use tokio_util::io::ReaderStream;

use crate::core::error::AppError;

const IMAGE_CACHE_CONTROL: &str = "public, max-age=300, must-revalidate";

pub(super) async fn image_response(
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

pub(crate) fn if_none_match_matches(value: &str, etag: &str) -> bool {
    let etag = etag.strip_prefix("W/").unwrap_or(etag);
    value.split(',').map(str::trim).any(|candidate| {
        if candidate == "*" {
            return true;
        }
        candidate.strip_prefix("W/").unwrap_or(candidate) == etag
    })
}
