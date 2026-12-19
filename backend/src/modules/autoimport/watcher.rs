use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use tokio::sync::Mutex;

pub(super) async fn watch_path(watcher: &Arc<Mutex<RecommendedWatcher>>, path: &Path) {
    if tokio::fs::metadata(path).await.is_ok() {
        let mut guard = watcher.lock().await;
        if let Err(error) = guard.watch(path, RecursiveMode::Recursive) {
            tracing::debug!(path = %path.display(), error = %error, "watch registration failed");
        }
    }
}

pub(super) async fn unwatch_path(watcher: &Arc<Mutex<RecommendedWatcher>>, path: &Path) {
    let mut guard = watcher.lock().await;
    if let Err(error) = guard.unwatch(path) {
        tracing::debug!(path = %path.display(), error = %error, "watch removal failed");
    }
}

pub(super) async fn refresh_watches(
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
