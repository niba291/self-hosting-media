use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

use crate::core::VIDEO_EXTENSIONS;
use crate::core::error::AppError;

#[derive(Debug, Clone, PartialEq)]
pub struct ScannedCatalog {
    pub items: Vec<ScannedItem>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ScannedItem {
    pub path: String,
    pub title: String,
    pub is_container: bool,
    pub parent_path: Option<String>,
    pub tags: Vec<String>,
    pub duration_secs: Option<f64>,
}

pub async fn generate_catalog(root: &Path) -> Result<ScannedCatalog, AppError> {
    let root = tokio::fs::canonicalize(root)
        .await
        .map_err(|error| AppError::Internal(format!("scan root unavailable: {error}")))?;
    let metadata = tokio::fs::metadata(&root)
        .await
        .map_err(|error| AppError::Internal(format!("scan root unavailable: {error}")))?;
    if !metadata.is_dir() {
        return Err(AppError::Internal(
            "scan root is not a directory".to_string(),
        ));
    }

    let mut visited: HashSet<PathBuf> = HashSet::from([root.clone()]);
    let mut pending: Vec<PathBuf> = vec![root.clone()];
    let mut items = Vec::new();

    while let Some(directory) = pending.pop() {
        let segments = relative_segments(&root, &directory);
        let container_path = path_to_slash(&directory);
        let tags: Vec<String> = segments.iter().map(|s| prettify_segment(s)).collect();

        if !segments.is_empty() {
            let raw_title = segments.last().cloned().unwrap_or_default();
            let parent_path = (segments.len() > 1)
                .then(|| directory.parent().map(path_to_slash).unwrap_or_default());
            items.push(ScannedItem {
                path: container_path.clone(),
                title: prettify_segment(&raw_title),
                is_container: true,
                parent_path,
                tags: tags.clone(),
                duration_secs: None,
            });
        }

        let mut entries = match tokio::fs::read_dir(&directory).await {
            Ok(entries) => entries,
            Err(error) => {
                return Err(scan_error(&directory, "scan directory unreadable", error));
            }
        };

        loop {
            let entry = match entries.next_entry().await {
                Ok(Some(entry)) => entry,
                Ok(None) => break,
                Err(error) => {
                    return Err(scan_error(&directory, "scan directory unreadable", error));
                }
            };
            let file_name = entry.file_name();
            let Some(file_name) = file_name.to_str() else {
                continue;
            };
            if is_ignored_name(file_name) {
                continue;
            }
            let path = entry.path();
            let file_type = match entry.file_type().await {
                Ok(file_type) => file_type,
                Err(error) => return Err(scan_error(&path, "scan entry unreadable", error)),
            };

            if file_type.is_symlink() {
                match tokio::fs::metadata(&path).await {
                    Ok(metadata) if metadata.is_dir() => {
                        let canonical = tokio::fs::canonicalize(&path).await.map_err(|error| {
                            scan_error(&path, "failed to resolve symlink", error)
                        })?;
                        if !visited.insert(canonical) {
                            continue;
                        }
                    }
                    Ok(metadata) if metadata.is_file() => {
                        if segments.is_empty() || !is_video_file(file_name) {
                            continue;
                        }
                        items.push(video_item(&container_path, &path, &tags));
                        continue;
                    }
                    Ok(_) => continue,
                    Err(error) => return Err(scan_error(&path, "scan symlink unreadable", error)),
                }
            } else if file_type.is_dir() {
                let canonical = tokio::fs::canonicalize(&path)
                    .await
                    .map_err(|error| scan_error(&path, "failed to resolve directory", error))?;
                if !visited.insert(canonical) {
                    continue;
                }
            } else if file_type.is_file() {
                if segments.is_empty() || !is_video_file(file_name) {
                    continue;
                }
                items.push(video_item(&container_path, &path, &tags));
                continue;
            } else {
                continue;
            }

            pending.push(path);
        }
    }

    items.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(ScannedCatalog { items })
}

fn scan_error(path: &Path, action: &str, error: impl std::fmt::Display) -> AppError {
    AppError::Internal(format!("{action} {}: {error}", path.display()))
}

fn video_item(container_path: &str, path: &Path, tags: &[String]) -> ScannedItem {
    ScannedItem {
        path: path_to_slash(path),
        title: child_title(path),
        is_container: false,
        parent_path: Some(container_path.to_string()),
        tags: tags.to_vec(),
        duration_secs: None,
    }
}

fn relative_segments(root: &Path, directory: &Path) -> Vec<String> {
    let relative = directory.strip_prefix(root).unwrap_or(directory);
    relative
        .components()
        .filter_map(|component| match component {
            Component::Normal(part) => part.to_str().map(ToString::to_string),
            _ => None,
        })
        .collect()
}

fn child_title(path: &Path) -> String {
    let stem = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default();
    let title = stem.replace(['_', '.'], " ");
    let title = title.trim();
    if title.is_empty() {
        stem.trim().to_string()
    } else {
        title.to_string()
    }
}

fn prettify_segment(segment: &str) -> String {
    let cleaned = segment
        .split(['_', '.'])
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if cleaned.is_empty() {
        segment.to_string()
    } else {
        cleaned
    }
}

fn path_to_slash(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn is_video_file(name: &str) -> bool {
    if is_ignored_file_name(name) {
        return false;
    }
    Path::new(name)
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            VIDEO_EXTENSIONS
                .iter()
                .any(|candidate| candidate.eq_ignore_ascii_case(extension))
        })
}

fn is_ignored_name(name: &str) -> bool {
    name.starts_with('.') || name == "@eaDir" || name == "#recycle"
}

fn is_ignored_file_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".part") || lower.ends_with(".tmp") || lower.ends_with(".!qb")
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn temp_root(label: &str) -> PathBuf {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let count = COUNTER.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock should be after epoch")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "selfhost-scan-{label}-{}-{nanos}-{count}",
            std::process::id()
        ))
    }

    #[tokio::test]
    async fn generates_containers_and_videos_from_subdirectories_only() {
        let root = temp_root("tree");
        std::fs::create_dir_all(root.join("tag-main/tag-1")).unwrap();
        std::fs::create_dir_all(root.join("tag_other")).unwrap();
        std::fs::create_dir_all(root.join("collection-misc")).unwrap();
        std::fs::create_dir_all(root.join(".hidden")).unwrap();
        std::fs::create_dir_all(root.join("@eaDir")).unwrap();
        std::fs::create_dir_all(root.join("collection-misc/.hidden-dir")).unwrap();
        std::fs::write(root.join("collection-misc/clip.mp4"), b"clip").unwrap();
        std::fs::write(root.join("collection-misc/broken.part"), b"part").unwrap();
        std::fs::write(root.join("collection-misc/note.txt"), b"note").unwrap();
        std::fs::write(root.join("collection-misc/.hidden.mp4"), b"hidden").unwrap();
        std::fs::write(root.join("loose.mp4"), b"loose").unwrap();

        let canonical = std::fs::canonicalize(&root).unwrap();
        let document = generate_catalog(&root).await.expect("scan should succeed");
        let root_text = path_to_slash(&canonical);
        let paths: Vec<String> = document
            .items
            .iter()
            .map(|item| item.path.clone())
            .collect();
        assert_eq!(
            paths,
            vec![
                format!("{root_text}/collection-misc"),
                format!("{root_text}/collection-misc/clip.mp4"),
                format!("{root_text}/tag-main"),
                format!("{root_text}/tag-main/tag-1"),
                format!("{root_text}/tag_other"),
            ]
        );

        let other = document
            .items
            .iter()
            .find(|item| item.path.ends_with("tag_other"))
            .expect("other container");
        assert!(other.is_container);
        assert_eq!(other.title, "tag other");
        assert_eq!(other.tags, vec!["tag other".to_string()]);
        assert_eq!(other.parent_path, None);

        let tag_one = document
            .items
            .iter()
            .find(|item| item.path.ends_with("tag-main/tag-1"))
            .expect("tag-1 container");
        assert!(tag_one.is_container);
        assert_eq!(tag_one.title, "tag-1");
        assert_eq!(
            tag_one.tags,
            vec!["tag-main".to_string(), "tag-1".to_string()]
        );
        assert_eq!(
            tag_one.parent_path.as_deref(),
            Some(format!("{root_text}/tag-main").as_str())
        );

        let clip = document
            .items
            .iter()
            .find(|item| item.path.ends_with("collection-misc/clip.mp4"))
            .expect("clip video");
        assert!(!clip.is_container);
        assert_eq!(clip.title, "clip");
        assert_eq!(
            clip.parent_path.as_deref(),
            Some(format!("{root_text}/collection-misc").as_str())
        );
        assert_eq!(clip.tags, vec!["collection-misc".to_string()]);
        assert_eq!(clip.duration_secs, None);

        assert_eq!(
            document
                .items
                .iter()
                .filter(|item| item.path.ends_with("loose.mp4"))
                .count(),
            0
        );

        std::fs::remove_dir_all(&root).unwrap();
    }

    #[tokio::test]
    async fn missing_or_non_directory_scan_root_is_an_error() {
        let missing = temp_root("missing");
        assert!(generate_catalog(&missing).await.is_err());

        let file = temp_root("file");
        std::fs::write(&file, b"not a directory").unwrap();
        assert!(generate_catalog(&file).await.is_err());
        std::fs::remove_file(&file).unwrap();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn follows_symlinks_and_avoids_cycles() {
        use std::os::unix::fs::symlink;

        let root = temp_root("links");
        let outside = temp_root("outside");
        std::fs::create_dir_all(root.join("collection")).unwrap();
        std::fs::create_dir_all(outside.join("nested")).unwrap();
        std::fs::write(outside.join("linked.mp4"), b"linked").unwrap();
        std::fs::write(outside.join("nested/deep.mp4"), b"deep").unwrap();
        symlink(&outside, root.join("collection/external")).unwrap();
        symlink(&root, root.join("collection/loop")).unwrap();

        let document = generate_catalog(&root)
            .await
            .expect("scan with symlinks should succeed");
        let canonical_root = std::fs::canonicalize(&root).unwrap();
        let root_text = path_to_slash(&canonical_root);
        let paths: Vec<String> = document
            .items
            .iter()
            .map(|item| item.path.clone())
            .collect();
        assert!(paths.contains(&format!("{root_text}/collection/external")));
        assert!(paths.contains(&format!("{root_text}/collection/external/nested")));
        assert!(paths.contains(&format!("{root_text}/collection/external/linked.mp4")));
        assert!(paths.contains(&format!("{root_text}/collection/external/nested/deep.mp4")));
        assert!(!paths.iter().any(|path| path.ends_with("collection/loop")));

        std::fs::remove_dir_all(&root).unwrap();
        std::fs::remove_dir_all(&outside).unwrap();
    }
}
