use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use super::paths::{is_relevant_path, resolve_container_root};
use super::run_import_when_idle;

#[test]
fn relevant_paths_cover_anything_under_scan_root_outside_thumb_cache() {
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
    assert!(is_relevant_path(
        Path::new("/srv/data/folders/Show.S01"),
        thumbs,
        scan_root
    ));
    assert!(is_relevant_path(
        Path::new("/srv/data/folders/poster.jpg"),
        thumbs,
        scan_root
    ));
    assert!(is_relevant_path(
        Path::new("/srv/data/folders/notes.txt"),
        thumbs,
        scan_root
    ));
    assert!(is_relevant_path(
        Path::new("/srv/data/folders/movie.mp4.part"),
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
        Path::new("/srv/data/folders2/a.mp4"),
        thumbs,
        scan_root
    ));
    assert!(!is_relevant_path(
        Path::new("/data/thumbnails/clip.mp4"),
        thumbs,
        scan_root
    ));

    let nested_thumbs = Path::new("/srv/data/folders/.thumbs");
    assert!(!is_relevant_path(
        Path::new("/srv/data/folders/.thumbs/clip.jpg"),
        nested_thumbs,
        scan_root
    ));
}

#[tokio::test]
async fn retries_import_after_conflict() {
    use crate::config::Config;
    use crate::state::AppState;

    let dir = std::env::temp_dir().join(format!(
        "selfhost-autoimport-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock should be after epoch")
            .as_nanos()
    ));
    let scan_root = dir.join("media");
    let cache = dir.join("thumbs");
    std::fs::create_dir_all(&scan_root).unwrap();
    std::fs::create_dir_all(&cache).unwrap();
    let database_url = format!("sqlite://{}?mode=rwc", dir.join("library.db").display());
    let pool = crate::core::db::connect(&database_url).await.unwrap();
    crate::core::db::migrate(&pool).await.unwrap();
    let state = AppState::new(
        Arc::new(Config {
            bind_addr: "127.0.0.1:0".parse().unwrap(),
            database_url,
            thumb_cache_dir: cache,
            watch_library: false,
            scan_root,
            import_on_startup: false,
            clear_thumb_cache_on_import: false,
            thumb_width: 320,
            thumb_cache_limit_bytes: 64 * 1024 * 1024,
            thumb_concurrency: 2,
            thumb_timeout: Duration::from_secs(10),
        }),
        pool,
    );

    let guard = state
        .import_runtime()
        .try_start()
        .expect("test should acquire import guard");
    let task_state = state.clone();
    let waiting = tokio::spawn(async move { run_import_when_idle(&task_state).await });

    tokio::time::sleep(Duration::from_millis(150)).await;
    drop(guard);

    let result = tokio::time::timeout(Duration::from_secs(5), waiting)
        .await
        .expect("retry should finish")
        .expect("task should join")
        .expect("import should succeed after conflict");
    assert_eq!(result.found, 0);

    std::fs::remove_dir_all(&dir).unwrap();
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
