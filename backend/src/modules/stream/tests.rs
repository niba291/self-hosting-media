use std::path::PathBuf;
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

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct TestEnv {
    dir: PathBuf,
    root: PathBuf,
    state: AppState,
    pool: SqlitePool,
}

impl TestEnv {
    async fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "selfhost-stream-test-{}-{}",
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
                media_root: root.clone(),
                thumb_cache_dir: cache,
                thumb_width: 320,
                thumb_cache_limit_bytes: 64 * 1024 * 1024,
                thumb_concurrency: 1,
                thumb_timeout: Duration::from_secs(5),
                library_json_path: dir.join("library.json"),
                import_on_startup: false,
                clear_thumb_cache_on_import: true,
            }),
            pool.clone(),
        );

        Self {
            dir,
            root,
            state,
            pool,
        }
    }

    fn file(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.root.join(name);
        std::fs::write(&path, bytes).unwrap();
        path
    }

    async fn insert(&self, id: i64, path: &str, is_container: bool, available: bool) {
        let kind = if is_container { "series" } else { "movie" };
        sqlx::query(
            "INSERT INTO media (id, path, kind, title, is_container, available) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(path)
        .bind(kind)
        .bind("Test")
        .bind(i64::from(is_container))
        .bind(i64::from(available))
        .execute(&self.pool)
        .await
        .unwrap();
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

fn sample_bytes() -> Vec<u8> {
    (0..5000).map(|index| (index % 251) as u8).collect()
}

async fn body_bytes(response: axum::response::Response) -> Vec<u8> {
    to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap()
        .to_vec()
}

#[tokio::test]
async fn full_stream_returns_200_with_headers() {
    let env = TestEnv::new().await;
    let bytes = sample_bytes();
    env.file("movie.mp4", &bytes);
    env.insert(1, "movie.mp4", false, true).await;

    let response = app(&env.state).oneshot(get("/1/stream")).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get(header::CONTENT_TYPE).unwrap(),
        "video/mp4"
    );
    assert_eq!(
        response.headers().get(header::CONTENT_LENGTH).unwrap(),
        "5000"
    );
    assert_eq!(
        response.headers().get(header::ACCEPT_RANGES).unwrap(),
        "bytes"
    );
    assert_eq!(
        response.headers().get(header::CACHE_CONTROL).unwrap(),
        "private, max-age=86400"
    );
    assert_eq!(
        response.headers().get(header::CONTENT_DISPOSITION).unwrap(),
        "inline; filename*=UTF-8''movie.mp4"
    );
    let etag = response
        .headers()
        .get(header::ETAG)
        .unwrap()
        .to_str()
        .unwrap();
    assert!(etag.starts_with('"') && etag.ends_with('"'));
    assert_eq!(body_bytes(response).await, bytes);
}

#[tokio::test]
async fn range_returns_206_with_content_range() {
    let env = TestEnv::new().await;
    env.file("movie.mp4", &sample_bytes());
    env.insert(1, "movie.mp4", false, true).await;

    let request = with_header(get("/1/stream"), header::RANGE, "bytes=0-1023");
    let response = app(&env.state).oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::PARTIAL_CONTENT);
    assert_eq!(
        response.headers().get(header::CONTENT_RANGE).unwrap(),
        "bytes 0-1023/5000"
    );
    assert_eq!(
        response.headers().get(header::CONTENT_LENGTH).unwrap(),
        "1024"
    );
    assert_eq!(body_bytes(response).await.len(), 1024);
}

#[tokio::test]
async fn suffix_range_returns_last_bytes() {
    let env = TestEnv::new().await;
    env.file("movie.mp4", &sample_bytes());
    env.insert(1, "movie.mp4", false, true).await;

    let request = with_header(get("/1/stream"), header::RANGE, "bytes=-100");
    let response = app(&env.state).oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::PARTIAL_CONTENT);
    assert_eq!(
        response.headers().get(header::CONTENT_RANGE).unwrap(),
        "bytes 4900-4999/5000"
    );
    assert_eq!(body_bytes(response).await.len(), 100);
}

#[tokio::test]
async fn unsatisfiable_range_returns_416() {
    let env = TestEnv::new().await;
    env.file("movie.mp4", &sample_bytes());
    env.insert(1, "movie.mp4", false, true).await;

    let request = with_header(get("/1/stream"), header::RANGE, "bytes=6000-");
    let response = app(&env.state).oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::RANGE_NOT_SATISFIABLE);
    assert_eq!(
        response.headers().get(header::CONTENT_RANGE).unwrap(),
        "bytes */5000"
    );
    assert!(body_bytes(response).await.is_empty());
}

#[tokio::test]
async fn invalid_range_falls_back_to_full_response() {
    let env = TestEnv::new().await;
    env.file("movie.mp4", &sample_bytes());
    env.insert(1, "movie.mp4", false, true).await;

    let request = with_header(get("/1/stream"), header::RANGE, "bytes=abc");
    let response = app(&env.state).oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_bytes(response).await.len(), 5000);
}

#[tokio::test]
async fn if_none_match_returns_304_with_etag() {
    let env = TestEnv::new().await;
    env.file("movie.mp4", &sample_bytes());
    env.insert(1, "movie.mp4", false, true).await;

    let first = app(&env.state).oneshot(get("/1/stream")).await.unwrap();
    let etag = first
        .headers()
        .get(header::ETAG)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();

    for value in [
        etag.clone(),
        format!("W/{etag}"),
        format!("\"other\", {etag}"),
        "*".to_string(),
    ] {
        let request = with_header(get("/1/stream"), header::IF_NONE_MATCH, &value);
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
async fn if_range_controls_partial_responses() {
    let env = TestEnv::new().await;
    env.file("movie.mp4", &sample_bytes());
    env.insert(1, "movie.mp4", false, true).await;

    let first = app(&env.state).oneshot(get("/1/stream")).await.unwrap();
    let etag = first
        .headers()
        .get(header::ETAG)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();

    let matching = with_header(
        with_header(get("/1/stream"), header::RANGE, "bytes=0-9"),
        header::IF_RANGE,
        &etag,
    );
    let response = app(&env.state).oneshot(matching).await.unwrap();
    assert_eq!(response.status(), StatusCode::PARTIAL_CONTENT);
    assert_eq!(body_bytes(response).await.len(), 10);

    let stale = with_header(
        with_header(get("/1/stream"), header::RANGE, "bytes=0-9"),
        header::IF_RANGE,
        "\"stale\"",
    );
    let response = app(&env.state).oneshot(stale).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_bytes(response).await.len(), 5000);
}

#[tokio::test]
async fn head_returns_headers_without_body() {
    let env = TestEnv::new().await;
    env.file("movie.mp4", &sample_bytes());
    env.insert(1, "movie.mp4", false, true).await;

    let request = Request::builder()
        .method("HEAD")
        .uri("/1/stream")
        .body(Body::empty())
        .unwrap();
    let response = app(&env.state).oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get(header::CONTENT_LENGTH).unwrap(),
        "5000"
    );
    assert_eq!(
        response.headers().get(header::ACCEPT_RANGES).unwrap(),
        "bytes"
    );
    assert!(body_bytes(response).await.is_empty());
}

#[tokio::test]
async fn container_and_unavailable_and_missing_are_404() {
    let env = TestEnv::new().await;
    env.file("movie.mp4", &sample_bytes());
    env.insert(1, "movie.mp4", true, true).await;
    env.insert(2, "unavailable.mp4", false, false).await;
    env.insert(3, "missing.mp4", false, true).await;

    for id in [1, 2, 3, 99] {
        let response = app(&env.state)
            .oneshot(get(&format!("/{id}/stream")))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND, "id {id}");
    }
}

#[cfg(unix)]
#[tokio::test]
async fn symlink_outside_media_root_is_403() {
    use std::os::unix::fs::symlink;

    let env = TestEnv::new().await;
    let outside = env.dir.join("outside.mp4");
    std::fs::write(&outside, sample_bytes()).unwrap();
    symlink(&outside, env.root.join("escape.mp4")).unwrap();
    env.insert(1, "escape.mp4", false, true).await;

    let response = app(&env.state).oneshot(get("/1/stream")).await.unwrap();

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let body = body_bytes(response).await;
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["error"], "forbidden");
}

#[tokio::test]
async fn database_path_wins_over_query_path() {
    let env = TestEnv::new().await;
    let bytes = sample_bytes();
    env.file("movie.mp4", &bytes);
    env.insert(1, "movie.mp4", false, true).await;

    let response = app(&env.state)
        .oneshot(get("/1/stream?path=/etc/passwd"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_bytes(response).await, bytes);
}

#[tokio::test]
async fn non_numeric_id_is_400() {
    let env = TestEnv::new().await;

    let response = app(&env.state).oneshot(get("/abc/stream")).await.unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = body_bytes(response).await;
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["error"], "bad_request");
}
