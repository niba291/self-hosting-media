use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use super::super::parser::{LibraryDocument, LibraryItem};
use super::expansion::expand_children;
use super::{PreparedImport, PreparedItem};

pub async fn prepare(
    document: LibraryDocument,
    base: &Path,
    existing_durations: &HashMap<String, (Option<i64>, Option<f64>)>,
) -> PreparedImport {
    let root = tokio::fs::canonicalize(base).await.ok();
    let mut source_items = document.items;
    let mut warnings = 0i64;
    let mut expanded = 0i64;

    if let Some(root) = &root {
        let outcome = expand_children(&mut source_items, root).await;
        warnings += outcome.warnings;
        expanded = outcome.expanded;
    }

    let mut items = Vec::with_capacity(source_items.len());
    let mut probe_jobs: Vec<(usize, PathBuf)> = Vec::new();
    for mut item in source_items {
        let state = inspect_item(root.as_deref(), &item).await;

        if state.available && !item.is_container && item.duration_secs.is_none() {
            if let Some((existing_mtime, existing_duration)) = existing_durations.get(&item.path)
                && *existing_mtime == state.mtime
                && existing_duration.is_some()
            {
                item.duration_secs = *existing_duration;
            } else if let Some(path) = &state.resolved_path {
                probe_jobs.push((items.len(), path.clone()));
            }
        }

        if state.warning.is_some() {
            warnings += 1;
        }

        items.push(PreparedItem {
            item,
            available: state.available,
            size_bytes: state.size_bytes,
            mtime: state.mtime,
            warning: state.warning,
        });
    }

    if !probe_jobs.is_empty() {
        let mut probe_set = tokio::task::JoinSet::new();
        for (index, path) in probe_jobs {
            probe_set.spawn(async move { (index, probe_duration(&path).await) });
        }
        while let Some(Ok((index, duration))) = probe_set.join_next().await {
            if let Some(prepared_item) = items.get_mut(index) {
                prepared_item.item.duration_secs = duration;
            }
        }
    }

    PreparedImport {
        items,
        warnings,
        expanded,
    }
}

struct ItemFsState {
    available: bool,
    size_bytes: Option<i64>,
    mtime: Option<i64>,
    warning: Option<String>,
    resolved_path: Option<PathBuf>,
}

async fn inspect_item(root: Option<&Path>, item: &LibraryItem) -> ItemFsState {
    let Some(root) = root else {
        return ItemFsState {
            available: false,
            size_bytes: None,
            mtime: None,
            warning: Some("library base directory is unavailable".to_string()),
            resolved_path: None,
        };
    };

    let candidate = root.join(&item.path);
    let warning = match tokio::fs::canonicalize(&candidate).await {
        Ok(canonical) => match tokio::fs::metadata(&canonical).await {
            Ok(metadata) => {
                let type_ok = if item.is_container {
                    metadata.is_dir()
                } else {
                    metadata.is_file()
                };
                if !type_ok {
                    return ItemFsState {
                        available: false,
                        size_bytes: None,
                        mtime: None,
                        warning: Some(if item.is_container {
                            "path is not a directory".to_string()
                        } else {
                            "path is not a file".to_string()
                        }),
                        resolved_path: Some(candidate),
                    };
                }
                let mtime = metadata
                    .modified()
                    .ok()
                    .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                    .map(|duration| duration.as_secs() as i64);
                return ItemFsState {
                    available: true,
                    size_bytes: (!item.is_container).then_some(metadata.len() as i64),
                    mtime,
                    warning: None,
                    resolved_path: Some(candidate),
                };
            }
            Err(error) => Some(format!("failed to read metadata: {error}")),
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Some("path not found".to_string())
        }
        Err(error) => Some(format!("failed to resolve path: {error}")),
    };

    ItemFsState {
        available: false,
        size_bytes: None,
        mtime: None,
        warning,
        resolved_path: Some(candidate),
    }
}

pub(super) async fn probe_duration(path: &Path) -> Option<f64> {
    let output = tokio::time::timeout(
        Duration::from_secs(10),
        tokio::process::Command::new("ffprobe")
            .args([
                "-v",
                "error",
                "-show_entries",
                "format=duration:stream=duration",
                "-of",
                "csv=p=0",
            ])
            .arg(path)
            .output(),
    )
    .await
    .ok()?
    .ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.trim().parse::<f64>().ok())
        .filter(|duration| duration.is_finite() && *duration >= 0.0)
        .reduce(f64::max)
}
