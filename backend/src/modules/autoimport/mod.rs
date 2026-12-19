mod debounce;
mod paths;
mod watcher;

#[cfg(test)]
mod tests;

use debounce::debounce;
use paths::{container_roots, is_relevant_kind, is_relevant_path};
use watcher::{refresh_watches, watch_path};

use std::sync::Arc;

use tokio::sync::{Mutex, mpsc};

use crate::state::AppState;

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
