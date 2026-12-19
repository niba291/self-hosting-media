use std::collections::HashSet;
use std::path::{Path, PathBuf};

use notify::EventKind;

use crate::core::VIDEO_EXTENSIONS;
use crate::state::AppState;

pub(super) fn is_relevant_kind(kind: &EventKind) -> bool {
    !matches!(kind, EventKind::Access(_) | EventKind::Other)
}

pub(super) fn is_relevant_path(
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

pub(super) fn has_video_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            VIDEO_EXTENSIONS
                .iter()
                .any(|candidate| candidate.eq_ignore_ascii_case(extension))
        })
}

pub(super) fn resolve_container_root(base: &Path, path: &str) -> PathBuf {
    let candidate = Path::new(path);
    if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        base.join(candidate)
    }
}

pub(super) async fn container_roots(state: &AppState) -> HashSet<PathBuf> {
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
