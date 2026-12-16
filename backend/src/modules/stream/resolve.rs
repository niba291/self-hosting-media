use std::path::PathBuf;
use std::time::UNIX_EPOCH;

use crate::core::error::AppError;
use crate::state::AppState;

#[derive(Debug)]
pub(super) struct ResolvedMedia {
    pub path: PathBuf,
    pub size: u64,
    pub modified_nanos: u128,
}

pub(super) async fn resolve(state: &AppState, id: i64) -> Result<ResolvedMedia, AppError> {
    let row = sqlx::query_as::<_, (String, i64, i64)>(
        "SELECT path, available, is_container FROM media WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(state.pool())
    .await?;

    let Some((path, available, is_container)) = row else {
        return Err(AppError::NotFound(format!("media {id} not found")));
    };
    if is_container != 0 {
        return Err(AppError::NotFound(format!("media {id} is a container")));
    }
    if available == 0 {
        return Err(AppError::NotFound(format!("media {id} is unavailable")));
    }

    let root = tokio::fs::canonicalize(state.library_base())
        .await
        .map_err(|err| AppError::Internal(format!("library base unavailable: {err}")))?;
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

    let modified_nanos = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);

    let (path, size, modified_nanos) =
        super::transcode::served_media(state, &canonical, modified_nanos, metadata.len()).await;

    Ok(ResolvedMedia {
        path,
        size,
        modified_nanos,
    })
}
