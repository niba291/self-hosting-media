use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use tokio::sync::{Mutex, mpsc};

use crate::state::AppState;

const VIDEO_EXTENSIONS: &[&str] = &["mp4", "mkv", "webm", "mov", "avi", "m4v", "ogv", "ts"];
const QUIET_PERIOD: Duration = Duration::from_secs(2);
const MAX_DEBOUNCE: Duration = Duration::from_secs(15);

pub async fn spawn(state: AppState) {
    if !state.config().watch_library {
        return;
    }

    let (tx, mut rx) = mpsc::unbounded_channel::<()>();
    let library_json_path = state.config().library_json_path.clone();
    let thumb_cache_dir = state.config().thumb_cache_dir.clone();
    let scan_root = state.config().scan_root.clone();
    let watcher = match notify::recommended_watcher(move |result: notify::Result<notify::Event>| {
        if let Ok(event) = result
            && is_relevant_kind(&event.kind)
            && event.paths.iter().any(|path| {
                is_relevant_path(
                    path,
                    &library_json_path,
                    &thumb_cache_dir,
                    scan_root.as_deref(),
                )
            })
        {
            let _ = tx.send(());
        }
    }) {
        Ok(watcher) => Arc::new(Mutex::new(watcher)),
        Err(error) => {
            tracing::warn!(error = %error, "library watcher unavailable; continuing without auto-import");
            return;
        }
    };

    let base = state.library_base().to_path_buf();
    watch_path(&watcher, &base).await;
    if let Some(scan_root) = state.scan_root() {
        watch_path(&watcher, scan_root).await;
    }
    let mut roots = container_roots(&state).await;
    for root in &roots {
        watch_path(&watcher, root).await;
    }
    tracing::info!(path = %base.display(), containers = roots.len(), "library watcher started");

    tokio::spawn(async move {
        loop {
            if rx.recv().await.is_none() {
                break;
            }
            if !debounce(&mut rx).await {
                break;
            }
            match crate::modules::import::run_import(&state).await {
                Ok(result) => tracing::info!(
                    run_id = result.run_id,
                    found = result.found,
                    created = result.created,
                    updated = result.updated,
                    removed = result.removed,
                    expanded = result.expanded,
                    warnings = result.warnings,
                    "auto-import finished"
                ),
                Err(error) => tracing::debug!(error = %error, "auto-import skipped or failed"),
            }
            let new_roots = container_roots(&state).await;
            refresh_watches(&watcher, &roots, &new_roots).await;
            roots = new_roots;
        }
    });
}

fn is_relevant_kind(kind: &EventKind) -> bool {
    !matches!(kind, EventKind::Access(_) | EventKind::Other)
}

fn is_relevant_path(
    path: &Path,
    library_json_path: &Path,
    thumb_cache_dir: &Path,
    scan_root: Option<&Path>,
) -> bool {
    if path == library_json_path {
        return true;
    }
    if path.starts_with(thumb_cache_dir) {
        return false;
    }
    if has_video_extension(path) {
        return true;
    }
    scan_root.is_some_and(|root| path.starts_with(root) && path.extension().is_none())
}

fn has_video_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            VIDEO_EXTENSIONS
                .iter()
                .any(|candidate| candidate.eq_ignore_ascii_case(extension))
        })
}

fn resolve_container_root(base: &Path, path: &str) -> PathBuf {
    let candidate = Path::new(path);
    if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        base.join(candidate)
    }
}

async fn watch_path(watcher: &Arc<Mutex<RecommendedWatcher>>, path: &Path) {
    if tokio::fs::metadata(path).await.is_ok() {
        let mut guard = watcher.lock().await;
        if let Err(error) = guard.watch(path, RecursiveMode::Recursive) {
            tracing::debug!(path = %path.display(), error = %error, "watch registration failed");
        }
    }
}

async fn unwatch_path(watcher: &Arc<Mutex<RecommendedWatcher>>, path: &Path) {
    let mut guard = watcher.lock().await;
    if let Err(error) = guard.unwatch(path) {
        tracing::debug!(path = %path.display(), error = %error, "watch removal failed");
    }
}

async fn refresh_watches(
    watcher: &Arc<Mutex<RecommendedWatcher>>,
    old_roots: &HashSet<PathBuf>,
    new_roots: &HashSet<PathBuf>,
) {
    for path in new_roots.difference(old_roots) {
        watch_path(watcher, path).await;
    }
    for path in old_roots.difference(new_roots) {
        unwatch_path(watcher, path).await;
    }
}

async fn container_roots(state: &AppState) -> HashSet<PathBuf> {
    let base = state.library_base().to_path_buf();
    let rows: Vec<String> =
        match sqlx::query_scalar("SELECT path FROM media WHERE is_container = 1")
            .fetch_all(state.pool())
            .await
        {
            Ok(rows) => rows,
            Err(_) => return HashSet::new(),
        };

    let mut roots = HashSet::new();
    for path in rows {
        let resolved = resolve_container_root(&base, &path);
        if resolved.starts_with(&base)
            || state
                .scan_root()
                .is_some_and(|root| resolved.starts_with(root))
        {
            continue;
        }
        if tokio::fs::metadata(&resolved).await.is_ok() {
            roots.insert(resolved);
        }
    }
    roots
}

async fn debounce(rx: &mut mpsc::UnboundedReceiver<()>) -> bool {
    let started = tokio::time::Instant::now();
    loop {
        match tokio::time::timeout(QUIET_PERIOD, rx.recv()).await {
            Ok(Some(())) => {
                if started.elapsed() >= MAX_DEBOUNCE {
                    return true;
                }
            }
            Ok(None) => return false,
            Err(_) => return true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relevant_paths_cover_json_and_videos_only() {
        let json = Path::new("/data/library.json");
        let thumbs = Path::new("/data/thumbnails");
        assert!(is_relevant_path(json, json, thumbs, None));
        assert!(is_relevant_path(
            Path::new("/data/folders/a.mp4"),
            json,
            thumbs,
            None
        ));
        assert!(is_relevant_path(
            Path::new("/srv/data/folders/b.MKV"),
            json,
            thumbs,
            None
        ));
        assert!(!is_relevant_path(
            Path::new("/data/library.db"),
            json,
            thumbs,
            None
        ));
        assert!(!is_relevant_path(
            Path::new("/data/library.db-wal"),
            json,
            thumbs,
            None
        ));
        assert!(!is_relevant_path(
            Path::new("/data/thumbnails/clip.mp4"),
            json,
            thumbs,
            None
        ));
        assert!(!is_relevant_path(
            Path::new("/data/folders/poster.jpg"),
            json,
            thumbs,
            None
        ));
        assert!(!is_relevant_path(
            Path::new("/data/folders/movie.mp4.part"),
            json,
            thumbs,
            None
        ));
    }

    #[test]
    fn relevant_paths_cover_new_directories_under_scan_root() {
        let json = Path::new("/data/library.json");
        let thumbs = Path::new("/data/thumbnails");
        let scan_root = Path::new("/srv/data/folders");
        assert!(is_relevant_path(
            Path::new("/srv/data/folders/new-collection"),
            json,
            thumbs,
            Some(scan_root)
        ));
        assert!(!is_relevant_path(
            Path::new("/srv/data/folders/notes.txt"),
            json,
            thumbs,
            Some(scan_root)
        ));
        assert!(!is_relevant_path(
            Path::new("/srv/data/folders/new-collection"),
            json,
            thumbs,
            None
        ));
    }

    #[test]
    fn container_roots_resolve_relative_and_absolute_paths() {
        let base = Path::new("/data");
        assert_eq!(
            resolve_container_root(base, "folders/game-h"),
            PathBuf::from("/data/folders/game-h")
        );
        assert_eq!(
            resolve_container_root(base, "/srv/data/folders/game-h"),
            PathBuf::from("/srv/data/folders/game-h")
        );
    }
}
