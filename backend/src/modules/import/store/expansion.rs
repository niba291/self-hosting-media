use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::super::parser::{ExpandMode, LibraryItem};
use crate::core::VIDEO_EXTENSIONS;

pub(super) struct ExpansionOutcome {
    pub(super) expanded: i64,
    pub(super) warnings: i64,
}

pub(super) async fn expand_children(items: &mut Vec<LibraryItem>, root: &Path) -> ExpansionOutcome {
    let explicit_paths: HashSet<String> = items.iter().map(|item| item.path.clone()).collect();
    let explicit_containers: HashSet<String> = items
        .iter()
        .filter(|item| item.is_container)
        .map(|item| item.path.clone())
        .collect();
    let parents_with_explicit_children: HashSet<&str> = items
        .iter()
        .filter(|item| !item.is_container)
        .filter_map(|item| item.parent_path.as_deref())
        .collect();
    let jobs: Vec<(String, Vec<String>, ExpandMode)> = items
        .iter()
        .filter_map(|item| {
            let mode = item.expand_children.or_else(|| {
                if item.is_container && !parents_with_explicit_children.contains(item.path.as_str())
                {
                    Some(ExpandMode::Recursive)
                } else {
                    None
                }
            })?;
            Some((item.path.clone(), item.tags.clone(), mode))
        })
        .collect();

    let mut used_paths = explicit_paths.clone();
    let mut generated = Vec::new();
    let mut warnings = 0i64;

    for (container_path, tags, mode) in jobs {
        let (children, unreadable) =
            scan_container(root, &container_path, mode, &explicit_containers).await;
        if unreadable {
            warnings += 1;
        }
        for child_path in children {
            if explicit_paths.contains(&child_path) || !used_paths.insert(child_path.clone()) {
                continue;
            }
            generated.push(LibraryItem {
                title: child_title(&child_path),
                path: child_path,
                is_container: false,
                expand_children: None,
                parent_path: Some(container_path.clone()),
                season_number: None,
                episode_number: None,
                year: None,
                duration_secs: None,
                description: None,
                rating_url: None,
                tags: tags.clone(),
                poster_path: None,
                banner_path: None,
                added_at: None,
            });
        }
    }

    generated.sort_by(|left, right| left.path.cmp(&right.path));
    let expanded = generated.len() as i64;
    items.extend(generated);

    ExpansionOutcome { expanded, warnings }
}

async fn scan_container(
    root: &Path,
    container_path: &str,
    mode: ExpandMode,
    explicit_containers: &HashSet<String>,
) -> (Vec<String>, bool) {
    let candidate = root.join(container_path);
    let Ok(canonical) = tokio::fs::canonicalize(&candidate).await else {
        return (Vec::new(), false);
    };
    let Ok(metadata) = tokio::fs::metadata(&canonical).await else {
        return (Vec::new(), false);
    };
    if !metadata.is_dir() {
        return (Vec::new(), false);
    }

    let mut pending: Vec<(PathBuf, String)> = vec![(canonical.clone(), String::new())];
    let mut visited: HashSet<PathBuf> = HashSet::from([canonical]);
    let mut children = Vec::new();
    let mut unreadable = false;

    while let Some((directory, relative_dir)) = pending.pop() {
        let mut entries = match tokio::fs::read_dir(&directory).await {
            Ok(entries) => entries,
            Err(_) => {
                unreadable = true;
                continue;
            }
        };

        loop {
            let entry = match entries.next_entry().await {
                Ok(Some(entry)) => entry,
                Ok(None) => break,
                Err(_) => {
                    unreadable = true;
                    break;
                }
            };
            let file_name = entry.file_name();
            let Some(file_name) = file_name.to_str() else {
                continue;
            };
            if is_ignored_name(file_name) {
                continue;
            }
            let file_type = match entry.file_type().await {
                Ok(file_type) => file_type,
                Err(_) => {
                    unreadable = true;
                    continue;
                }
            };

            let path = entry.path();
            let is_dir = if file_type.is_symlink() {
                match tokio::fs::metadata(&path).await {
                    Ok(metadata) if metadata.is_dir() => true,
                    Ok(metadata) if metadata.is_file() => false,
                    _ => continue,
                }
            } else if file_type.is_dir() {
                true
            } else if file_type.is_file() {
                false
            } else {
                continue;
            };

            if is_dir {
                if mode == ExpandMode::Direct {
                    continue;
                }
                let child_relative = join_slash(&relative_dir, file_name);
                let child_path = join_slash(container_path, &child_relative);
                if explicit_containers.contains(&child_path) {
                    continue;
                }
                let Ok(canonical_dir) = tokio::fs::canonicalize(&path).await else {
                    continue;
                };
                if !visited.insert(canonical_dir.clone()) {
                    continue;
                }
                pending.push((canonical_dir, child_relative));
                continue;
            }

            if is_ignored_file_name(file_name) || !has_video_extension(file_name) {
                continue;
            }
            match tokio::fs::metadata(&path).await {
                Ok(metadata) if metadata.is_file() => {}
                _ => continue,
            }
            let child_relative = join_slash(&relative_dir, file_name);
            children.push(join_slash(container_path, &child_relative));
        }
    }

    children.sort();
    (children, unreadable)
}

fn join_slash(base: &str, name: &str) -> String {
    if base.is_empty() {
        name.to_string()
    } else {
        format!("{base}/{name}")
    }
}

fn child_title(path: &str) -> String {
    let stem = Path::new(path)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or(path);
    let title = stem.replace(['_', '.'], " ");
    let title = title.trim();
    if title.is_empty() {
        stem.trim().to_string()
    } else {
        title.to_string()
    }
}

fn is_ignored_name(name: &str) -> bool {
    name.starts_with('.') || name == "@eaDir" || name == "#recycle"
}

fn is_ignored_file_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".part") || lower.ends_with(".tmp") || lower.ends_with(".!qb")
}

fn has_video_extension(name: &str) -> bool {
    Path::new(name)
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            VIDEO_EXTENSIONS
                .iter()
                .any(|candidate| candidate.eq_ignore_ascii_case(extension))
        })
}
