use std::path::{Path, PathBuf};

use super::paths::{is_relevant_path, resolve_container_root};

#[test]
fn relevant_paths_cover_videos_and_directories_under_scan_root() {
    let thumbs = Path::new("/data/thumbnails");
    let scan_root = Path::new("/srv/data/folders");
    assert!(is_relevant_path(
        Path::new("/srv/data/folders/a.mp4"),
        thumbs,
        scan_root
    ));
    assert!(is_relevant_path(
        Path::new("/srv/data/folders/b.MKV"),
        thumbs,
        scan_root
    ));
    assert!(is_relevant_path(
        Path::new("/srv/data/folders/new-collection"),
        thumbs,
        scan_root
    ));
    assert!(!is_relevant_path(
        Path::new("/srv/data/folders/notes.txt"),
        thumbs,
        scan_root
    ));
    assert!(!is_relevant_path(
        Path::new("/data/library.db"),
        thumbs,
        scan_root
    ));
    assert!(!is_relevant_path(
        Path::new("/data/library.db-wal"),
        thumbs,
        scan_root
    ));
    assert!(!is_relevant_path(
        Path::new("/srv/data/folders/poster.jpg"),
        thumbs,
        scan_root
    ));
    assert!(!is_relevant_path(
        Path::new("/srv/data/folders/movie.mp4.part"),
        thumbs,
        scan_root
    ));
    assert!(!is_relevant_path(
        Path::new("/data/thumbnails/clip.mp4"),
        thumbs,
        scan_root
    ));
}

#[test]
fn container_roots_resolve_relative_and_absolute_paths() {
    let base = Path::new("/data");
    assert_eq!(
        resolve_container_root(base, "folders/collection-misc"),
        PathBuf::from("/data/folders/collection-misc")
    );
    assert_eq!(
        resolve_container_root(base, "/srv/data/folders/collection-misc"),
        PathBuf::from("/srv/data/folders/collection-misc")
    );
}
