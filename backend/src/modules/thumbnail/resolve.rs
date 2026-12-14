use std::path::PathBuf;
use std::time::UNIX_EPOCH;

use crate::core::error::AppError;
use crate::state::AppState;

#[derive(Debug, Clone)]
pub(super) struct MediaSource {
    pub path: PathBuf,
    pub size: u64,
    pub mtime_secs: u64,
    pub mtime_nanos: u32,
    pub duration_secs: Option<f64>,
}

pub(super) async fn media_root(state: &AppState) -> Result<PathBuf, AppError> {
    tokio::fs::canonicalize(state.media_root())
        .await
        .map_err(|err| AppError::Internal(format!("media root unavailable: {err}")))
}

pub(super) async fn resolve(state: &AppState, id: i64) -> Result<MediaSource, AppError> {
    let row = sqlx::query_as::<_, (String, i64, i64, Option<f64>)>(
        "SELECT path, available, is_container, duration_secs FROM media WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(state.pool())
    .await?;

    let Some((path, available, is_container, duration_secs)) = row else {
        return Err(AppError::NotFound(format!("media {id} not found")));
    };
    if is_container != 0 {
        return Err(AppError::NotFound(format!("media {id} is a container")));
    }
    if available == 0 {
        return Err(AppError::NotFound(format!("media {id} is unavailable")));
    }

    let root = media_root(state).await?;
    let candidate = root.join(&path);
    let canonical = tokio::fs::canonicalize(&candidate)
        .await
        .map_err(|err| match err.kind() {
            std::io::ErrorKind::NotFound => {
                AppError::NotFound(format!("media {id} file not found"))
            }
            std::io::ErrorKind::PermissionDenied => {
                AppError::Forbidden(format!("media {id} permission denied"))
            }
            _ => AppError::Internal(format!("failed to resolve media {id}: {err}")),
        })?;

    if !canonical.starts_with(&root) {
        return Err(AppError::Forbidden(format!(
            "media {id} path escapes MEDIA_ROOT"
        )));
    }

    let metadata = tokio::fs::metadata(&canonical)
        .await
        .map_err(|err| match err.kind() {
            std::io::ErrorKind::NotFound => {
                AppError::NotFound(format!("media {id} file not found"))
            }
            std::io::ErrorKind::PermissionDenied => {
                AppError::Forbidden(format!("media {id} permission denied"))
            }
            _ => AppError::Internal(format!("failed to read media {id}: {err}")),
        })?;
    if !metadata.is_file() {
        return Err(AppError::NotFound(format!("media {id} is not a file")));
    }

    let modified = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok());

    Ok(MediaSource {
        path: canonical,
        size: metadata.len(),
        mtime_secs: modified.map(|value| value.as_secs()).unwrap_or(0),
        mtime_nanos: modified.map(|value| value.subsec_nanos()).unwrap_or(0),
        duration_secs,
    })
}
