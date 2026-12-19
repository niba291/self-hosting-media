mod key;
mod locks;
mod markers;
mod prune;
mod render;

use std::path::{Path, PathBuf};
use std::time::Duration;

use tracing::{debug, info};

use crate::core::error::AppError;
use crate::state::AppState;

use super::Variant;
use super::resolve::MediaSource;

pub(super) use key::file_etag;

const FAILURE_TTL: Duration = Duration::from_secs(300);
const RETRY_TTL: Duration = Duration::from_secs(60);
const TMP_TTL: Duration = Duration::from_secs(300);
const CLEANUP_MIN_AGE: Duration = Duration::from_secs(60);

pub(super) struct Cached {
    pub path: PathBuf,
    pub etag: String,
}

pub(super) async fn get_or_generate(
    state: &AppState,
    source: &MediaSource,
    variant: Variant,
    width: u32,
) -> Result<Cached, AppError> {
    let dir = state.config().thumb_cache_dir.clone();
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|err| AppError::Internal(format!("failed to create thumbnail cache: {err}")))?;

    let key = key::cache_key(source, width, variant);
    let lock = locks::lock_for(&key);
    let mut in_flight = locks::InFlight {
        key: key.clone(),
        guard: None,
    };
    in_flight.guard = Some(lock.lock_owned().await);

    let cache_file = dir.join(format!("{key}.jpg"));
    if tokio::fs::metadata(&cache_file).await.is_ok() {
        debug!(variant = variant.as_str(), "thumbnail cache hit");
        return Ok(cached(&cache_file, &key));
    }

    let fail_file = dir.join(format!("{key}.fail"));
    let retry_file = dir.join(format!("{key}.retry"));
    if let Some(message) = markers::marker_message(&fail_file, FAILURE_TTL).await {
        return Err(AppError::Unavailable(message));
    }
    if let Some(message) = markers::marker_message(&retry_file, RETRY_TTL).await {
        return Err(AppError::Unavailable(message));
    }

    let semaphore = locks::semaphore(state.config().thumb_concurrency);
    let _permit = semaphore
        .acquire_owned()
        .await
        .map_err(|_| AppError::Unavailable("thumbnail semaphore unavailable".to_string()))?;

    let tmp_file = dir.join(format!("{key}.jpg.tmp"));
    let started = std::time::Instant::now();
    let result = render::render_variant(state, source, variant, width, &tmp_file).await;
    let outcome = if result.is_ok() { "ok" } else { "error" };
    info!(
        variant = variant.as_str(),
        width,
        duration_ms = started.elapsed().as_millis() as u64,
        result = outcome,
        "thumbnail cache miss"
    );

    match result {
        Ok(()) => {
            tokio::fs::rename(&tmp_file, &cache_file)
                .await
                .map_err(|err| AppError::Internal(format!("failed to publish thumbnail: {err}")))?;
            let _ = tokio::fs::remove_file(&fail_file).await;
            let _ = tokio::fs::remove_file(&retry_file).await;
            prune::prune_cache(&dir, state.config().thumb_cache_limit_bytes).await;

            Ok(cached(&cache_file, &key))
        }
        Err(err) => {
            let _ = tokio::fs::remove_file(&tmp_file).await;
            markers::record_failure(&fail_file, &retry_file, &err).await;
            Err(err.into())
        }
    }
}

fn cached(path: &Path, key: &str) -> Cached {
    Cached {
        path: path.to_path_buf(),
        etag: format!("\"{key}\""),
    }
}
