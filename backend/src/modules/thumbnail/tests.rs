use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use sqlx::SqlitePool;
use tower::ServiceExt;

use crate::config::Config;
use crate::state::AppState;

use super::{Variant, parse_width};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct TestEnv {
    dir: PathBuf,
    root: PathBuf,
    cache: PathBuf,
    state: AppState,
    pool: SqlitePool,
}

impl TestEnv {
    async fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "selfhost-thumb-test-{}-{}",
            std::process::id(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        let root = dir.join("media");
        let cache = dir.join("thumbs");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(&cache).unwrap();

        let database_url = format!("sqlite://{}?mode=rwc", dir.join("library.db").display());
        let pool = crate::core::db::connect(&database_url).await.unwrap();
        crate::core::db::migrate(&pool).await.unwrap();

        let state = AppState::new(
            Arc::new(Config {
                bind_addr: "127.0.0.1:0".parse().unwrap(),
                database_url,
                thumb_cache_dir: cache.clone(),
                thumb_width: 320,
                thumb_cache_limit_bytes: 64 * 1024 * 1024,
                thumb_concurrency: 2,
                thumb_timeout: Duration::from_secs(10),
                library_json_path: root.join("library.json"),
                watch_library: false,
                scan_root: None,
                import_on_startup: false,
                clear_thumb_cache_on_import: true,
            }),
            pool.clone(),
        );

        Self {
            dir,
            root,
            cache,
            state,
            pool,
        }
    }

    fn file(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.root.join(name);
        std::fs::write(&path, bytes).unwrap();
        path
    }

    async fn insert(
        &self,
        id: i64,
        path: &str,
        is_container: bool,
        available: bool,
        duration: Option<f64>,
    ) {
        let kind = if is_container { "series" } else { "movie" };
        sqlx::query(
            "INSERT INTO media (id, path, kind, title, is_container, available, duration_secs) VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(path)
        .bind(kind)
        .bind("Test")
        .bind(i64::from(is_container))
        .bind(i64::from(available))
        .bind(duration)
        .execute(&self.pool)
        .await
        .unwrap();
    }

    fn cache_files(&self) -> Vec<PathBuf> {
        std::fs::read_dir(&self.cache)
            .unwrap()
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .collect()
    }
}

impl Drop for TestEnv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn app(state: &AppState) -> Router {
    super::router().with_state(state.clone())
}

fn get(uri: &str) -> Request<Body> {
    Request::builder().uri(uri).body(Body::empty()).unwrap()
}

fn with_header(mut request: Request<Body>, name: header::HeaderName, value: &str) -> Request<Body> {
    request.headers_mut().insert(name, value.parse().unwrap());
    request
}

async fn body_bytes(response: axum::response::Response) -> Vec<u8> {
    to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap()
        .to_vec()
}

fn tool_available(tool: &str) -> bool {
    std::process::Command::new(tool)
        .arg("-version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok()
}

fn media_tools_available() -> bool {
    if !tool_available("ffmpeg") || !tool_available("ffprobe") {
        eprintln!("skipping: ffmpeg/ffprobe not available");
        return false;
    }
    true
}

fn make_video(path: &Path, size: &str) {
    let input = format!("testsrc=size={size}:rate=10");
    let status = std::process::Command::new("ffmpeg")
        .args(["-y", "-loglevel", "error", "-f", "lavfi", "-i", &input])
        .args(["-t", "1", "-pix_fmt", "yuv420p"])
        .arg(path)
        .status()
        .unwrap();
    assert!(status.success(), "failed to generate test video");
}

fn image_size(path: &Path) -> (u32, u32) {
    let output = std::process::Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=width,height",
            "-of",
            "csv=p=0",
        ])
        .arg(path)
        .output()
        .unwrap();
    assert!(output.status.success(), "ffprobe failed");
    let text = String::from_utf8_lossy(&output.stdout);
    let mut parts = text.trim().split(',');
    let width = parts.next().unwrap().parse().unwrap();
    let height = parts.next().unwrap().parse().unwrap();
    (width, height)
}

fn cache_jpegs(env: &TestEnv) -> Vec<PathBuf> {
    env.cache_files()
        .into_iter()
        .filter(|path| path.extension().is_some_and(|ext| ext == "jpg"))
        .collect()
}

fn cache_jpeg(env: &TestEnv) -> PathBuf {
    let mut jpegs = cache_jpegs(env);
    assert_eq!(jpegs.len(), 1, "expected exactly one cached jpeg");
    jpegs.remove(0)
}

#[test]
fn width_validation_accepts_documented_range() {
    assert_eq!(parse_width(None, 320).unwrap(), 320);
    assert_eq!(parse_width(Some("64"), 320).unwrap(), 64);
    assert_eq!(parse_width(Some("1024"), 320).unwrap(), 1024);
    assert!(parse_width(Some("63"), 320).is_err());
    assert!(parse_width(Some("1025"), 320).is_err());
    assert!(parse_width(Some("abc"), 320).is_err());
    assert!(parse_width(Some(""), 320).is_err());
}

#[test]
fn if_none_match_accepts_lists_weak_tags_and_star() {
    assert!(super::if_none_match_matches("\"abc\"", "\"abc\""));
    assert!(super::if_none_match_matches("W/\"abc\"", "\"abc\""));
    assert!(super::if_none_match_matches(
        "\"other\", \"abc\"",
        "\"abc\""
    ));
    assert!(super::if_none_match_matches("*", "\"abc\""));
    assert!(!super::if_none_match_matches("\"other\"", "\"abc\""));
}

#[test]
fn variants_have_distinct_names() {
    assert_ne!(Variant::Thumbnail.as_str(), Variant::Banner.as_str());
}

#[tokio::test]
async fn thumbnail_returns_jpeg_and_honours_if_none_match() {
    if !media_tools_available() {
        return;
    }
    let env = TestEnv::new().await;
    let video = env.root.join("movie.mp4");
    make_video(&video, "320x240");
    env.insert(1, "movie.mp4", false, true, Some(1.0)).await;

    let response = app(&env.state).oneshot(get("/1/thumbnail")).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get(header::CONTENT_TYPE).unwrap(),
        "image/jpeg"
    );
    assert_eq!(
        response.headers().get(header::CACHE_CONTROL).unwrap(),
        "public, max-age=86400"
    );
    assert_eq!(
        response
            .headers()
            .get(header::X_CONTENT_TYPE_OPTIONS)
            .unwrap(),
        "nosniff"
    );
    let etag = response
        .headers()
        .get(header::ETAG)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    let length = response
        .headers()
        .get(header::CONTENT_LENGTH)
        .unwrap()
        .to_str()
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let body = body_bytes(response).await;
    assert_eq!(body.len(), length);
    assert!(body.starts_with(&[0xFF, 0xD8]), "expected a JPEG body");
    assert_eq!(image_size(&cache_jpeg(&env)).0, 320);

    for value in [
        etag.clone(),
        format!("W/{etag}"),
        format!("\"other\", {etag}"),
        "*".to_string(),
    ] {
        let request = with_header(get("/1/thumbnail"), header::IF_NONE_MATCH, &value);
        let response = app(&env.state).oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_MODIFIED, "{value}");
        assert_eq!(
            response
                .headers()
                .get(header::ETAG)
                .unwrap()
                .to_str()
                .unwrap(),
            etag
        );
        assert!(body_bytes(response).await.is_empty());
    }
}

#[tokio::test]
async fn width_query_changes_cache_key_without_upscaling() {
    if !media_tools_available() {
        return;
    }
    let env = TestEnv::new().await;
    let video = env.root.join("movie.mp4");
    make_video(&video, "320x240");
    env.insert(1, "movie.mp4", false, true, Some(1.0)).await;

    let tiny_video = env.root.join("tiny.mp4");
    make_video(&tiny_video, "32x24");
    env.insert(2, "tiny.mp4", false, true, Some(1.0)).await;

    let default = app(&env.state).oneshot(get("/1/thumbnail")).await.unwrap();
    let default_etag = default
        .headers()
        .get(header::ETAG)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert_eq!(default.status(), StatusCode::OK);
    assert_eq!(image_size(&cache_jpeg(&env)).0, 320);
    let before = cache_jpegs(&env);

    let small = app(&env.state)
        .oneshot(get("/1/thumbnail?w=64"))
        .await
        .unwrap();
    assert_eq!(small.status(), StatusCode::OK);
    let small_etag = small
        .headers()
        .get(header::ETAG)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert_ne!(default_etag, small_etag);

    let small_cache: Vec<PathBuf> = cache_jpegs(&env)
        .into_iter()
        .filter(|path| !before.contains(path))
        .collect();
    assert_eq!(small_cache.len(), 1);
    assert_eq!(image_size(&small_cache[0]).0, 64);

    let before_tiny = cache_jpegs(&env);
    let upscaled = app(&env.state).oneshot(get("/2/thumbnail")).await.unwrap();
    assert_eq!(upscaled.status(), StatusCode::OK);
    let tiny_cache: Vec<PathBuf> = cache_jpegs(&env)
        .into_iter()
        .filter(|path| !before_tiny.contains(path))
        .collect();
    assert_eq!(tiny_cache.len(), 1);
    assert_eq!(image_size(&tiny_cache[0]), (32, 24));

    for value in ["63", "1025", "abc"] {
        let response = app(&env.state)
            .oneshot(get(&format!("/1/thumbnail?w={value}")))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "w={value}");
    }
}

#[tokio::test]
async fn banner_is_16_9_and_ignores_width() {
    if !media_tools_available() {
        return;
    }
    let env = TestEnv::new().await;
    let video = env.root.join("movie.mp4");
    make_video(&video, "320x240");
    env.insert(1, "movie.mp4", false, true, Some(1.0)).await;

    let response = app(&env.state).oneshot(get("/1/banner")).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get(header::CONTENT_TYPE).unwrap(),
        "image/jpeg"
    );
    assert!(body_bytes(response).await.starts_with(&[0xFF, 0xD8]));
    assert_eq!(image_size(&cache_jpeg(&env)), (1280, 720));

    let ignored = app(&env.state)
        .oneshot(get("/1/banner?w=not-a-number"))
        .await
        .unwrap();
    assert_eq!(ignored.status(), StatusCode::OK);
}

#[tokio::test]
async fn banner_file_is_preferred_over_generation() {
    if !media_tools_available() {
        return;
    }
    let env = TestEnv::new().await;
    let video = env.root.join("movie.mp4");
    make_video(&video, "320x240");
    env.insert(1, "movie.mp4", false, true, Some(1.0)).await;

    let custom = b"custom-banner-bytes";
    env.file("banner.jpg", custom);

    let response = app(&env.state).oneshot(get("/1/banner")).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get(header::CONTENT_TYPE).unwrap(),
        "image/jpeg"
    );
    assert_eq!(
        response.headers().get(header::CACHE_CONTROL).unwrap(),
        "public, max-age=86400"
    );
    let etag = response
        .headers()
        .get(header::ETAG)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert_eq!(body_bytes(response).await, custom);

    let request = with_header(get("/1/banner"), header::IF_NONE_MATCH, &etag);
    let response = app(&env.state).oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::NOT_MODIFIED);
    assert!(body_bytes(response).await.is_empty());
}

#[tokio::test]
async fn container_serves_poster_and_banner_sidecars() {
    let env = TestEnv::new().await;
    std::fs::create_dir_all(env.root.join("Show")).unwrap();
    env.file("Show/poster.png", b"fake-poster-png");
    env.file("Show/banner.jpg", b"fake-banner-jpeg");
    env.insert(1, "Show", true, true, None).await;

    let poster = app(&env.state).oneshot(get("/1/thumbnail")).await.unwrap();
    assert_eq!(poster.status(), StatusCode::OK);
    assert_eq!(
        poster.headers().get(header::CONTENT_TYPE).unwrap(),
        "image/png"
    );
    assert_eq!(body_bytes(poster).await, b"fake-poster-png".to_vec());

    let banner = app(&env.state).oneshot(get("/1/banner")).await.unwrap();
    assert_eq!(banner.status(), StatusCode::OK);
    assert_eq!(
        banner.headers().get(header::CONTENT_TYPE).unwrap(),
        "image/jpeg"
    );
    assert_eq!(body_bytes(banner).await, b"fake-banner-jpeg".to_vec());
}

#[tokio::test]
async fn explicit_artwork_is_preferred_over_sidecar() {
    let env = TestEnv::new().await;
    std::fs::create_dir_all(env.root.join("Show")).unwrap();
    env.file("Show/poster.png", b"fake-poster-png");
    env.file("Show/custom-poster.webp", b"explicit-poster");
    env.file("Show/custom-banner.png", b"explicit-banner");
    env.insert(1, "Show", true, true, None).await;
    sqlx::query(
        "UPDATE media SET thumbnail_path = 'Show/custom-poster.webp', banner_path = 'Show/custom-banner.png' WHERE id = 1",
    )
    .execute(&env.pool)
    .await
    .unwrap();

    let poster = app(&env.state).oneshot(get("/1/thumbnail")).await.unwrap();
    assert_eq!(poster.status(), StatusCode::OK);
    assert_eq!(
        poster.headers().get(header::CONTENT_TYPE).unwrap(),
        "image/webp"
    );
    assert_eq!(body_bytes(poster).await, b"explicit-poster".to_vec());

    let banner = app(&env.state).oneshot(get("/1/banner")).await.unwrap();
    assert_eq!(banner.status(), StatusCode::OK);
    assert_eq!(
        banner.headers().get(header::CONTENT_TYPE).unwrap(),
        "image/png"
    );
    assert_eq!(body_bytes(banner).await, b"explicit-banner".to_vec());
}

#[tokio::test]
async fn missing_or_empty_explicit_artwork_falls_back_to_sidecar() {
    let env = TestEnv::new().await;
    std::fs::create_dir_all(env.root.join("Show")).unwrap();
    env.file("Show/poster.png", b"sidecar-poster");
    env.file("Show/empty-banner.png", b"");
    env.insert(1, "Show", true, true, None).await;
    sqlx::query(
        "UPDATE media SET thumbnail_path = 'Show/missing.png', banner_path = 'Show/empty-banner.png' WHERE id = 1",
    )
    .execute(&env.pool)
    .await
    .unwrap();
    env.file("Show/banner.jpg", b"sidecar-banner");

    let poster = app(&env.state).oneshot(get("/1/thumbnail")).await.unwrap();
    assert_eq!(poster.status(), StatusCode::OK);
    assert_eq!(body_bytes(poster).await, b"sidecar-poster".to_vec());

    let banner = app(&env.state).oneshot(get("/1/banner")).await.unwrap();
    assert_eq!(banner.status(), StatusCode::OK);
    assert_eq!(body_bytes(banner).await, b"sidecar-banner".to_vec());
}

#[tokio::test]
async fn explicit_artwork_outside_library_base_is_served() {
    let env = TestEnv::new().await;
    std::fs::create_dir_all(env.root.join("Show")).unwrap();
    let outside = env.dir.join("outside.png");
    std::fs::write(&outside, b"outside").unwrap();
    env.insert(1, "Show", true, true, None).await;
    sqlx::query("UPDATE media SET thumbnail_path = '../outside.png' WHERE id = 1")
        .execute(&env.pool)
        .await
        .unwrap();

    let response = app(&env.state).oneshot(get("/1/thumbnail")).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_bytes(response).await, b"outside".to_vec());
}

#[tokio::test]
async fn container_without_sidecar_uses_first_episode_frame() {
    if !media_tools_available() {
        return;
    }
    let env = TestEnv::new().await;
    std::fs::create_dir_all(env.root.join("Show")).unwrap();
    make_video(&env.root.join("Show/E01.mp4"), "320x240");
    make_video(&env.root.join("Show/E02.mp4"), "320x240");
    env.insert(1, "Show", true, true, None).await;
    env.insert(2, "Show/E01.mp4", false, true, Some(1.0)).await;
    env.insert(3, "Show/E02.mp4", false, true, Some(1.0)).await;
    sqlx::query("UPDATE media SET parent_id = 1, episode_number = 1 WHERE id = 2")
        .execute(&env.pool)
        .await
        .unwrap();
    sqlx::query("UPDATE media SET parent_id = 1, episode_number = 2 WHERE id = 3")
        .execute(&env.pool)
        .await
        .unwrap();

    let thumb = app(&env.state).oneshot(get("/1/thumbnail")).await.unwrap();
    assert_eq!(thumb.status(), StatusCode::OK);
    assert_eq!(
        thumb.headers().get(header::CONTENT_TYPE).unwrap(),
        "image/jpeg"
    );

    let banner = app(&env.state).oneshot(get("/1/banner")).await.unwrap();
    assert_eq!(banner.status(), StatusCode::OK);
}

#[tokio::test]
async fn container_without_direct_episodes_uses_descendant_frame() {
    if !media_tools_available() {
        return;
    }
    let env = TestEnv::new().await;
    std::fs::create_dir_all(env.root.join("Anime/Neo")).unwrap();
    make_video(&env.root.join("Anime/Neo/E01.mp4"), "320x240");
    env.insert(1, "Anime", true, true, None).await;
    env.insert(2, "Anime/Neo", true, true, None).await;
    env.insert(3, "Anime/Neo/E01.mp4", false, true, Some(1.0))
        .await;
    sqlx::query("UPDATE media SET parent_id = 1 WHERE id = 2")
        .execute(&env.pool)
        .await
        .unwrap();
    sqlx::query("UPDATE media SET parent_id = 2, episode_number = 1 WHERE id = 3")
        .execute(&env.pool)
        .await
        .unwrap();

    let thumb = app(&env.state).oneshot(get("/1/thumbnail")).await.unwrap();
    assert_eq!(thumb.status(), StatusCode::OK);
    assert_eq!(
        thumb.headers().get(header::CONTENT_TYPE).unwrap(),
        "image/jpeg"
    );
}

#[tokio::test]
async fn container_thumbnail_falls_back_when_first_episode_fails() {
    if !media_tools_available() {
        return;
    }
    let env = TestEnv::new().await;
    std::fs::create_dir_all(env.root.join("Show")).unwrap();
    env.file("Show/bad.mp4", b"not a video");
    make_video(&env.root.join("Show/good.mp4"), "320x240");
    env.insert(1, "Show", true, true, None).await;
    env.insert(2, "Show/bad.mp4", false, true, Some(1.0)).await;
    env.insert(3, "Show/good.mp4", false, true, Some(1.0)).await;
    sqlx::query("UPDATE media SET parent_id = 1 WHERE id IN (2, 3)")
        .execute(&env.pool)
        .await
        .unwrap();

    let thumb = app(&env.state).oneshot(get("/1/thumbnail")).await.unwrap();
    assert_eq!(thumb.status(), StatusCode::OK);
    assert_eq!(
        thumb.headers().get(header::CONTENT_TYPE).unwrap(),
        "image/jpeg"
    );
}

#[tokio::test]
async fn missing_media_unsupported_types_and_containers_are_404() {
    let env = TestEnv::new().await;
    env.file("note.txt", b"hello");
    env.insert(1, "note.txt", false, true, None).await;
    env.insert(2, "missing.mp4", false, true, None).await;
    env.insert(3, "show", true, true, None).await;
    env.insert(4, "unavailable.mp4", false, false, None).await;

    for id in [1, 2, 3, 4, 99] {
        for variant in ["thumbnail", "banner"] {
            let response = app(&env.state)
                .oneshot(get(&format!("/{id}/{variant}")))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::NOT_FOUND, "{id}/{variant}");
        }
    }

    let response = app(&env.state)
        .oneshot(get("/abc/thumbnail"))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn generation_failure_is_cached_and_returns_503() {
    if !media_tools_available() {
        return;
    }
    let env = TestEnv::new().await;
    env.file("broken.mp4", b"this is not a video");
    env.insert(1, "broken.mp4", false, true, None).await;

    let first = app(&env.state).oneshot(get("/1/thumbnail")).await.unwrap();
    assert_eq!(first.status(), StatusCode::SERVICE_UNAVAILABLE);
    let first_body = body_bytes(first).await;
    let first_json: serde_json::Value = serde_json::from_slice(&first_body).unwrap();
    assert_eq!(first_json["error"], "service_unavailable");

    let markers: Vec<PathBuf> = env
        .cache_files()
        .into_iter()
        .filter(|path| path.extension().is_some_and(|ext| ext == "fail"))
        .collect();
    assert_eq!(markers.len(), 1);
    let marker_message = std::fs::read_to_string(&markers[0]).unwrap();

    let second = app(&env.state).oneshot(get("/1/thumbnail")).await.unwrap();
    assert_eq!(second.status(), StatusCode::SERVICE_UNAVAILABLE);
    let second_body = body_bytes(second).await;
    let second_json: serde_json::Value = serde_json::from_slice(&second_body).unwrap();
    assert_eq!(second_json["error"], "service_unavailable");
    assert_eq!(second_json["message"], marker_message);
}

#[tokio::test]
async fn concurrent_requests_share_a_single_cache_entry() {
    if !media_tools_available() {
        return;
    }
    let env = TestEnv::new().await;
    let video = env.root.join("movie.mp4");
    make_video(&video, "320x240");
    env.insert(1, "movie.mp4", false, true, Some(1.0)).await;

    let first = app(&env.state).oneshot(get("/1/thumbnail"));
    let second = app(&env.state).oneshot(get("/1/thumbnail"));
    let (first, second) = tokio::join!(first, second);

    assert_eq!(first.unwrap().status(), StatusCode::OK);
    assert_eq!(second.unwrap().status(), StatusCode::OK);
    let jpegs: Vec<PathBuf> = env
        .cache_files()
        .into_iter()
        .filter(|path| path.extension().is_some_and(|ext| ext == "jpg"))
        .collect();
    assert_eq!(jpegs.len(), 1);
}
