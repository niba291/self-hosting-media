mod content;
mod range;
mod resolve;
#[cfg(test)]
mod tests;
mod transcode;

use axum::Router;
use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::response::Response;
use axum::routing::get;
use tokio_util::io::ReaderStream;

use crate::core::error::AppError;
use crate::state::AppState;

use range::RangeSelection;

const CACHE_CONTROL: &str = "private, max-age=86400";
const STREAM_CHUNK_BYTES: usize = 512 * 1024;

pub fn router() -> Router<AppState> {
    Router::new().route("/{id}/stream", get(stream).head(stream))
}

async fn stream(
    State(state): State<AppState>,
    Path(raw_id): Path<String>,
    method: Method,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    let id = parse_id(&raw_id)?;
    let media = resolve::resolve(&state, id).await?;

    let etag = content::etag(&media.path, media.modified_nanos, media.size);
    let content_type = content::content_type(&media.path);
    let content_disposition = content::content_disposition(&content::file_name(&media.path));
    let is_head = method == Method::HEAD;

    let if_none_match = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|value| value.to_str().ok());
    if if_none_match.is_some_and(|value| content::etag_matches(value, &etag)) {
        return build_response(
            StatusCode::NOT_MODIFIED,
            content_type,
            &etag,
            &content_disposition,
            None,
            None,
            Body::empty(),
        );
    }

    let range_header = headers
        .get(header::RANGE)
        .and_then(|value| value.to_str().ok())
        .filter(|_| {
            headers
                .get(header::IF_RANGE)
                .and_then(|value| value.to_str().ok())
                .is_none_or(|if_range| content::etag_matches(if_range, &etag))
        });

    match range::parse(range_header, media.size) {
        RangeSelection::Full => {
            let file = open_file(&media.path).await?;
            let body = if is_head {
                Body::empty()
            } else {
                Body::from_stream(ReaderStream::with_capacity(file, STREAM_CHUNK_BYTES))
            };
            build_response(
                StatusCode::OK,
                content_type,
                &etag,
                &content_disposition,
                Some(media.size),
                None,
                body,
            )
        }
        RangeSelection::Partial(byte_range) => {
            let file = open_file(&media.path).await?;
            let body = if is_head {
                Body::empty()
            } else {
                let taken = content::seek_and_take(file, byte_range).await?;
                Body::from_stream(ReaderStream::with_capacity(taken, STREAM_CHUNK_BYTES))
            };
            build_response(
                StatusCode::PARTIAL_CONTENT,
                content_type,
                &etag,
                &content_disposition,
                Some(byte_range.len()),
                Some(format!(
                    "bytes {}-{}/{}",
                    byte_range.start, byte_range.end, media.size
                )),
                body,
            )
        }
        RangeSelection::Unsatisfiable => build_response(
            StatusCode::RANGE_NOT_SATISFIABLE,
            content_type,
            &etag,
            &content_disposition,
            None,
            Some(format!("bytes */{}", media.size)),
            Body::empty(),
        ),
    }
}

fn parse_id(raw: &str) -> Result<i64, AppError> {
    raw.parse::<i64>()
        .map_err(|_| AppError::BadRequest(format!("invalid media id: {raw}")))
}

async fn open_file(path: &std::path::Path) -> Result<tokio::fs::File, AppError> {
    tokio::fs::File::open(path)
        .await
        .map_err(|err| match err.kind() {
            std::io::ErrorKind::NotFound => {
                AppError::NotFound(format!("media file not found: {}", path.display()))
            }
            std::io::ErrorKind::PermissionDenied => {
                AppError::Forbidden(format!("permission denied: {}", path.display()))
            }
            _ => AppError::Internal(format!("failed to open media file: {err}")),
        })
}

fn build_response(
    status: StatusCode,
    content_type: &'static str,
    etag: &str,
    content_disposition: &str,
    content_length: Option<u64>,
    content_range: Option<String>,
    body: Body,
) -> Result<Response, AppError> {
    let mut response = Response::new(body);
    *response.status_mut() = status;

    response
        .headers_mut()
        .insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    response
        .headers_mut()
        .insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    response
        .headers_mut()
        .insert(header::ETAG, header_value(etag)?);
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static(CACHE_CONTROL),
    );
    response.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        header_value(content_disposition)?,
    );
    if let Some(length) = content_length {
        response
            .headers_mut()
            .insert(header::CONTENT_LENGTH, header_value(&length.to_string())?);
    }
    if let Some(range) = content_range {
        response
            .headers_mut()
            .insert(header::CONTENT_RANGE, header_value(&range)?);
    }

    Ok(response)
}

fn header_value(value: &str) -> Result<HeaderValue, AppError> {
    HeaderValue::from_str(value)
        .map_err(|_| AppError::Internal(format!("invalid header value: {value}")))
}
