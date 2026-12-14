use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime};

use sha2::{Digest, Sha256};
use tokio::sync::{Mutex as AsyncMutex, OwnedMutexGuard, Semaphore};
use tracing::{debug, info, warn};

use crate::core::error::AppError;
use crate::state::AppState;

use super::Variant;
use super::generate::{self, GenerationError};
use super::resolve::MediaSource;

const FAILURE_TTL: Duration = Duration::from_secs(3600);
const RETRY_TTL: Duration = Duration::from_secs(60);
const TMP_TTL: Duration = Duration::from_secs(300);
const CLEANUP_MIN_AGE: Duration = Duration::from_secs(60);

pub(super) struct Cached {
    pub path: PathBuf,
    pub etag: String,
}

pub(super) fn cache_key(source: &MediaSource, width: u32, variant: Variant) -> String {
    let input = format!(
        "{}|{}|{}|{}|{}|{}",
        source.path.to_string_lossy(),
        source.mtime_secs,
        source.mtime_nanos,
        source.size,
        width,
        variant.as_str()
    );
    hash_key(&input)
}

pub(super) fn file_etag(path: &Path, modified_nanos: u128, size: u64) -> String {
    let digest =
        Sha256::digest(format!("{}|{modified_nanos}|{size}", path.to_string_lossy()).as_bytes());
    let bytes: &[u8] = digest.as_ref();
    let mut etag = String::with_capacity(bytes.len() * 2 + 2);
    etag.push('"');
    for byte in bytes {
        let _ = write!(etag, "{byte:02x}");
    }
    etag.push('"');
    etag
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

    let key = cache_key(source, width, variant);
    let lock = lock_for(&key);
    let mut in_flight = InFlight {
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
    if let Some(message) = marker_message(&fail_file, FAILURE_TTL).await {
        return Err(AppError::Unavailable(message));
    }
    if let Some(message) = marker_message(&retry_file, RETRY_TTL).await {
        return Err(AppError::Unavailable(message));
    }

    let semaphore = semaphore(state.config().thumb_concurrency);
    let _permit = semaphore
        .acquire_owned()
        .await
        .map_err(|_| AppError::Unavailable("thumbnail semaphore unavailable".to_string()))?;

    let tmp_file = dir.join(format!("{key}.jpg.tmp"));
    let started = std::time::Instant::now();
    let result = render_variant(state, source, variant, width, &tmp_file).await;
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
            prune_cache(&dir, state.config().thumb_cache_limit_bytes).await;

            Ok(cached(&cache_file, &key))
        }
        Err(err) => {
            let _ = tokio::fs::remove_file(&tmp_file).await;
            record_failure(&fail_file, &retry_file, &err).await;
            Err(err.into())
        }
    }
}

async fn render_variant(
    state: &AppState,
    source: &MediaSource,
    variant: Variant,
    width: u32,
    tmp_file: &Path,
) -> Result<(), GenerationError> {
    let timeout = state.config().thumb_timeout;

    match variant {
        Variant::Thumbnail => {
            match generate::render(variant, &source.path, tmp_file, "0.1", width, timeout).await {
                Ok(()) => Ok(()),
                Err(GenerationError::NoOutput) => {
                    let _ = tokio::fs::remove_file(tmp_file).await;
                    generate::render(variant, &source.path, tmp_file, "0", width, timeout).await
                }
                Err(err) => Err(err),
            }
        }
        Variant::Banner => {
            let seek = match source.duration_secs {
                Some(duration) if duration > 0.0 => format!("{:.3}", duration * 0.2),
                _ => "0.1".to_string(),
            };
            generate::render(variant, &source.path, tmp_file, &seek, width, timeout).await
        }
    }
}

fn cached(path: &Path, key: &str) -> Cached {
    Cached {
        path: path.to_path_buf(),
        etag: format!("\"{key}\""),
    }
}

fn hash_key(input: &str) -> String {
    let digest = Sha256::digest(input.as_bytes());
    let bytes: &[u8] = digest.as_ref();
    let mut hex = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

fn locks() -> &'static Mutex<HashMap<String, Arc<AsyncMutex<()>>>> {
    static LOCKS: OnceLock<Mutex<HashMap<String, Arc<AsyncMutex<()>>>>> = OnceLock::new();
    LOCKS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn lock_for(key: &str) -> Arc<AsyncMutex<()>> {
    let mut locks = locks().lock().unwrap_or_else(|err| err.into_inner());
    locks
        .entry(key.to_string())
        .or_insert_with(|| Arc::new(AsyncMutex::new(())))
        .clone()
}

fn semaphore(limit: usize) -> Arc<Semaphore> {
    static SEMAPHORES: OnceLock<Mutex<HashMap<usize, Arc<Semaphore>>>> = OnceLock::new();
    let semaphores = SEMAPHORES.get_or_init(|| Mutex::new(HashMap::new()));
    let mut semaphores = semaphores.lock().unwrap_or_else(|err| err.into_inner());
    semaphores
        .entry(limit.max(1))
        .or_insert_with(|| Arc::new(Semaphore::new(limit.max(1))))
        .clone()
}

struct InFlight {
    key: String,
    guard: Option<OwnedMutexGuard<()>>,
}

impl Drop for InFlight {
    fn drop(&mut self) {
        drop(self.guard.take());
        let mut locks = locks().lock().unwrap_or_else(|err| err.into_inner());
        if locks
            .get(&self.key)
            .is_some_and(|entry| Arc::strong_count(entry) == 1)
        {
            locks.remove(&self.key);
        }
    }
}

async fn marker_message(path: &Path, ttl: Duration) -> Option<String> {
    let metadata = tokio::fs::metadata(path).await.ok()?;
    let age = metadata.modified().ok()?.elapsed().ok()?;
    if age > ttl {
        let _ = tokio::fs::remove_file(path).await;
        return None;
    }

    let message = tokio::fs::read_to_string(path).await.unwrap_or_default();
    Some(if message.trim().is_empty() {
        "thumbnail generation failed recently".to_string()
    } else {
        message
    })
}

async fn record_failure(fail_file: &Path, retry_file: &Path, err: &GenerationError) {
    let message = err.message();
    if err.is_transient() {
        let _ = tokio::fs::write(retry_file, message).await;
    } else {
        let _ = tokio::fs::write(fail_file, message).await;
    }
}

async fn prune_cache(dir: &Path, limit_bytes: u64) {
    let mut entries = match tokio::fs::read_dir(dir).await {
        Ok(entries) => entries,
        Err(err) => {
            warn!(error = %err, "failed to read thumbnail cache directory");
            return;
        }
    };
    let mut files: Vec<(SystemTime, u64, PathBuf)> = Vec::new();
    let mut total = 0u64;
    let now = SystemTime::now();

    while let Ok(Some(entry)) = entries.next_entry().await {
        let metadata = match entry.metadata().await {
            Ok(metadata) => metadata,
            Err(_) => continue,
        };
        if !metadata.is_file() {
            continue;
        }
        let path = entry.path();
        let modified = metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH);
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let marker_ttl = if name.ends_with(".fail") {
            Some(FAILURE_TTL)
        } else if name.ends_with(".retry") {
            Some(RETRY_TTL)
        } else if name.ends_with(".tmp") || name.ends_with(".tmp.jpg") {
            Some(TMP_TTL)
        } else {
            None
        };
        if marker_ttl.is_some_and(|ttl| now.duration_since(modified).unwrap_or_default() > ttl) {
            let _ = tokio::fs::remove_file(&path).await;
            continue;
        }
        let size = metadata.len();
        total += size;
        files.push((modified, size, path));
    }

    if total <= limit_bytes {
        return;
    }

    files.sort_by_key(|file| file.0);
    for (modified, size, path) in files {
        if total <= limit_bytes {
            break;
        }
        if now.duration_since(modified).unwrap_or_default() < CLEANUP_MIN_AGE {
            continue;
        }
        if tokio::fs::remove_file(&path).await.is_ok() {
            total = total.saturating_sub(size);
        }
    }
}
