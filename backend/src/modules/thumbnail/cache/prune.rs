use std::path::{Path, PathBuf};
use std::time::SystemTime;

use tracing::warn;

use super::{CLEANUP_MIN_AGE, FAILURE_TTL, RETRY_TTL, TMP_TTL};

pub(super) async fn prune_cache(dir: &Path, limit_bytes: u64) {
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
