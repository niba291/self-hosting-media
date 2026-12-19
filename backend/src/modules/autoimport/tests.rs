use std::path::{Path, PathBuf};

use super::paths::{is_relevant_path, resolve_container_root};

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
