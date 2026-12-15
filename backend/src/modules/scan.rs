use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

use crate::core::error::AppError;
use crate::modules::import::parser::{LibraryDocument, LibraryItem};

pub async fn generate_document(root: &Path) -> Result<LibraryDocument, AppError> {
    let metadata = tokio::fs::metadata(root)
        .await
        .map_err(|error| AppError::Internal(format!("scan root unavailable: {error}")))?;
    if !metadata.is_dir() {
        return Err(AppError::Internal(
            "scan root is not a directory".to_string(),
        ));
    }

    let mut visited: HashSet<PathBuf> = HashSet::new();
    if let Ok(canonical) = tokio::fs::canonicalize(root).await {
        visited.insert(canonical);
    }

    let mut directories: Vec<PathBuf> = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(directory) = stack.pop() {
        let mut entries = match tokio::fs::read_dir(&directory).await {
            Ok(entries) => entries,
            Err(error) => {
                tracing::warn!(path = %directory.display(), error = %error, "scan directory unreadable");
                continue;
            }
        };
        loop {
            let entry = match entries.next_entry().await {
                Ok(Some(entry)) => entry,
                Ok(None) => break,
                Err(_) => continue,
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
                Err(_) => continue,
            };
            let path = entry.path();
            let is_dir = if file_type.is_symlink() {
                matches!(tokio::fs::metadata(&path).await, Ok(metadata) if metadata.is_dir())
            } else {
                file_type.is_dir()
            };
            if !is_dir {
                continue;
            }
            let Ok(canonical) = tokio::fs::canonicalize(&path).await else {
                continue;
            };
            if !visited.insert(canonical) {
                continue;
            }
            directories.push(path.clone());
            stack.push(path);
        }
    }

    directories.sort();
    let items = directories
        .iter()
        .map(|directory| container_item(root, directory))
        .collect();
    Ok(LibraryDocument { items })
}

fn container_item(root: &Path, directory: &Path) -> LibraryItem {
    let relative = directory.strip_prefix(root).unwrap_or(directory);
    let segments: Vec<String> = relative
        .components()
        .filter_map(|component| match component {
            Component::Normal(part) => part.to_str().map(ToString::to_string),
            _ => None,
        })
        .collect();
    let title = segments
        .last()
        .cloned()
        .unwrap_or_else(|| directory.to_string_lossy().into_owned());
    let parent_path = if segments.len() > 1 {
        directory.parent().map(path_to_slash)
    } else {
        None
    };

    LibraryItem {
        path: path_to_slash(directory),
        kind: "video".to_string(),
        title,
        is_container: true,
        expand_children: None,
        parent_path,
        season_number: None,
        episode_number: None,
        year: None,
        duration_secs: None,
        description: None,
        rating_url: None,
        nsfw: false,
        tags: segments,
        poster_path: None,
        banner_path: None,
        added_at: None,
    }
}

fn path_to_slash(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn is_ignored_name(name: &str) -> bool {
    name.starts_with('.') || name == "@eaDir" || name == "#recycle"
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
    async fn generates_containers_from_subdirectories_only() {
        let root = temp_root("tree");
        std::fs::create_dir_all(root.join("overwatch/kiriko")).unwrap();
        std::fs::create_dir_all(root.join("game-h")).unwrap();
        std::fs::create_dir_all(root.join(".hidden")).unwrap();
        std::fs::create_dir_all(root.join("@eaDir")).unwrap();
        std::fs::write(root.join("game-h/clip.mp4"), b"clip").unwrap();
        std::fs::write(root.join("loose.mp4"), b"loose").unwrap();

        let document = generate_document(&root).await.expect("scan should succeed");
        let paths: Vec<String> = document
            .items
            .iter()
            .map(|item| item.path.clone())
            .collect();
        let root_text = path_to_slash(&root);
        assert_eq!(
            paths,
            vec![
                format!("{root_text}/game-h"),
                format!("{root_text}/overwatch"),
                format!("{root_text}/overwatch/kiriko"),
            ]
        );

        let kiriko = &document.items[2];
        assert_eq!(kiriko.kind, "video");
        assert!(kiriko.is_container);
        assert_eq!(kiriko.title, "kiriko");
        assert_eq!(
            kiriko.tags,
            vec!["overwatch".to_string(), "kiriko".to_string()]
        );
        assert_eq!(
            kiriko.parent_path.as_deref(),
            Some(format!("{root_text}/overwatch").as_str())
        );
        assert_eq!(document.items[0].parent_path, None);

        std::fs::remove_dir_all(&root).unwrap();
    }

    #[tokio::test]
    async fn missing_scan_root_is_an_error() {
        let root = temp_root("missing");
        assert!(generate_document(&root).await.is_err());
    }
}
