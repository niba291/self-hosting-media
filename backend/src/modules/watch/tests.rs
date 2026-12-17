use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use tower::ServiceExt;

use crate::app;
use crate::config::Config;
use crate::state::AppState;

struct TestApp {
    router: Router,
    pool: SqlitePool,
}

impl TestApp {
    async fn new() -> Self {
        let path = unique_path("db");
        let options = SqliteConnectOptions::new()
            .filename(&path)
            .create_if_missing(true)
            .foreign_keys(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(2)
            .connect_with(options)
            .await
            .expect("test database should connect");
        crate::core::db::migrate(&pool)
            .await
            .expect("test database should migrate");

        let config = Arc::new(Config {
            bind_addr: "127.0.0.1:0".parse().expect("bind addr"),
            database_url: "sqlite::memory:".to_string(),
            thumb_cache_dir: temp_base().join("thumbnails"),
            thumb_width: 320,
            thumb_cache_limit_bytes: 512 * 1024 * 1024,
            thumb_concurrency: 2,
            thumb_timeout: Duration::from_secs(15),
            library_json_path: temp_base().join("library.json"),
            watch_library: false,
            scan_root: None,
            import_on_startup: false,
            clear_thumb_cache_on_import: true,
        });
        let state = AppState::new(config, pool.clone());
        let router = app::create_app(state);
        Self { router, pool }
    }

    async fn request(&self, method: Method, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
        let mut builder = Request::builder().method(method).uri(uri);
        let body = match body {
            Some(value) => {
                builder = builder.header(header::CONTENT_TYPE, "application/json");
                Body::from(value.to_string())
            }
            None => Body::empty(),
        };
        let response = self
            .router
            .clone()
            .oneshot(builder.body(body).expect("request should build"))
            .await
            .expect("request should be handled");
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("response body should be readable");
        let value = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap_or(Value::Null)
        };
        (status, value)
    }

    async fn get(&self, uri: &str) -> (StatusCode, Value) {
        self.request(Method::GET, uri, None).await
    }

    async fn put(&self, uri: &str, body: Value) -> (StatusCode, Value) {
        self.request(Method::PUT, uri, Some(body)).await
    }

    async fn patch(&self, uri: &str, body: Value) -> (StatusCode, Value) {
        self.request(Method::PATCH, uri, Some(body)).await
    }
}

fn temp_base() -> PathBuf {
    let base = PathBuf::from("/tmp/opencode/b4-watch-tests");
    std::fs::create_dir_all(&base).expect("test temp dir should exist");
    base
}

fn unique_path(label: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let count = COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock should be after epoch")
        .as_nanos();
    temp_base().join(format!("{label}-{}-{nanos}-{count}", std::process::id()))
}

fn flag(value: bool) -> i64 {
    if value { 1 } else { 0 }
}

#[allow(dead_code)]
struct Seed {
    id: i64,
    kind: String,
    title: String,
    available: bool,
    is_container: bool,
    parent_id: Option<i64>,
    episode_number: Option<i64>,
    created_at: Option<String>,
    updated_at: Option<String>,
}

impl Seed {
    fn new(id: i64, kind: &str, title: &str) -> Self {
        Self {
            id,
            kind: kind.to_string(),
            title: title.to_string(),
            available: true,
            is_container: false,
            parent_id: None,
            episode_number: None,
            created_at: None,
            updated_at: None,
        }
    }

    fn unavailable(mut self) -> Self {
        self.available = false;
        self
    }

    fn container(mut self) -> Self {
        self.is_container = true;
        self
    }

    fn episode(mut self, number: i64, parent_id: i64) -> Self {
        self.episode_number = Some(number);
        self.parent_id = Some(parent_id);
        self
    }

    fn child_of(mut self, parent_id: i64) -> Self {
        self.parent_id = Some(parent_id);
        self
    }
}

async fn insert_media(pool: &SqlitePool, seed: Seed) {
    sqlx::query(
        "INSERT INTO media (id, path, title, episode_number, parent_id, is_container, available, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, COALESCE(?, datetime('now')), COALESCE(?, datetime('now')))",
    )
    .bind(seed.id)
    .bind(format!("{}.mp4", seed.id))
    .bind(&seed.title)
    .bind(seed.episode_number)
    .bind(seed.parent_id)
    .bind(flag(seed.is_container))
    .bind(flag(seed.available))
    .bind(&seed.created_at)
    .bind(&seed.updated_at)
    .execute(pool)
    .await
    .expect("media seed should insert");
}

async fn insert_watch_state(
    pool: &SqlitePool,
    media_id: i64,
    position: f64,
    duration: Option<f64>,
    status: &str,
    favorite: bool,
    updated_at: &str,
) {
    sqlx::query(
        "INSERT INTO watch_state (media_id, position_secs, duration_secs, status, favorite, updated_at) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(media_id)
    .bind(position)
    .bind(duration)
    .bind(status)
    .bind(flag(favorite))
    .bind(updated_at)
    .execute(pool)
    .await
    .expect("watch state seed should insert");
}

async fn watch_row_count(pool: &SqlitePool, media_id: i64) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM watch_state WHERE media_id = ?")
        .bind(media_id)
        .fetch_one(pool)
        .await
        .expect("watch rows should count")
}

fn continue_ids(value: &Value) -> Vec<i64> {
    value["items"]
        .as_array()
        .expect("items should be an array")
        .iter()
        .map(|item| item["media"]["id"].as_i64().expect("media id"))
        .collect()
}

#[tokio::test]
async fn put_transitions_none_watching_watched() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;

    let (status, body) = app
        .put(
            "/api/media/1/watch-state",
            json!({ "positionSecs": 500, "durationSecs": 1000 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["positionSecs"], 500.0);
    assert_eq!(body["durationSecs"], 1000.0);
    assert_eq!(body["status"], "watching");
    assert_eq!(body["favorite"], false);
    let updated_at = body["updatedAt"].as_str().expect("updatedAt");
    assert!(updated_at.contains('T'), "updatedAt {updated_at}");
    assert!(updated_at.ends_with('Z'), "updatedAt {updated_at}");

    let (status, body) = app
        .put(
            "/api/media/1/watch-state",
            json!({ "positionSecs": 960, "durationSecs": 1000 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["status"], "watched");
    assert_eq!(body["positionSecs"], 960.0);

    let (status, body) = app.get("/api/media/1").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["watchState"]["status"], "watched");
    assert_eq!(body["progressPct"], 96.0);
}

#[tokio::test]
async fn put_is_idempotent() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;

    let (status, first) = app
        .put(
            "/api/media/1/watch-state",
            json!({ "positionSecs": 300, "durationSecs": 900 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (status, second) = app
        .put(
            "/api/media/1/watch-state",
            json!({ "positionSecs": 300, "durationSecs": 900 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(first["positionSecs"], second["positionSecs"]);
    assert_eq!(first["durationSecs"], second["durationSecs"]);
    assert_eq!(first["status"], second["status"]);
    assert_eq!(first["favorite"], second["favorite"]);
    assert_eq!(watch_row_count(&app.pool, 1).await, 1);
}

#[tokio::test]
async fn put_below_five_seconds_creates_no_state() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;

    let (status, body) = app
        .put(
            "/api/media/1/watch-state",
            json!({ "positionSecs": 2, "durationSecs": 1000 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["status"], "none");
    assert_eq!(body["positionSecs"], 0.0);
    assert_eq!(body["durationSecs"], Value::Null);
    assert_eq!(body["favorite"], false);
    assert_eq!(watch_row_count(&app.pool, 1).await, 0);

    let (status, body) = app
        .put(
            "/api/media/1/watch-state",
            json!({ "positionSecs": 500, "durationSecs": 1000 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "watching");

    let (status, body) = app
        .put(
            "/api/media/1/watch-state",
            json!({ "positionSecs": 1, "durationSecs": 1000 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["positionSecs"], 500.0);
    assert_eq!(body["status"], "watching");
}

#[tokio::test]
async fn put_short_progress_and_threshold_boundary() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Short Progress")).await;
    insert_media(&app.pool, Seed::new(2, "movie", "At Threshold")).await;
    insert_media(&app.pool, Seed::new(3, "movie", "Below Threshold")).await;

    let (status, body) = app
        .put(
            "/api/media/1/watch-state",
            json!({ "positionSecs": 10, "durationSecs": 1000 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["status"], "watching");

    let (status, body) = app
        .put(
            "/api/media/2/watch-state",
            json!({ "positionSecs": 95, "durationSecs": 100 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "watched");

    let (status, body) = app
        .put(
            "/api/media/3/watch-state",
            json!({ "positionSecs": 94, "durationSecs": 100 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "watching");
}

#[tokio::test]
async fn put_does_not_downgrade_watched() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;

    let (status, _) = app
        .patch("/api/media/1/watch-state", json!({ "status": "watched" }))
        .await;
    assert_eq!(status, StatusCode::OK);

    let (status, body) = app
        .put(
            "/api/media/1/watch-state",
            json!({ "positionSecs": 100, "durationSecs": 1000 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["status"], "watched");
    assert_eq!(body["positionSecs"], 100.0);
}

#[tokio::test]
async fn put_rejects_invalid_bodies() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;

    for body in [
        json!({ "positionSecs": 10, "durationSecs": 0 }),
        json!({ "positionSecs": 10, "durationSecs": -5 }),
        json!({ "positionSecs": -1, "durationSecs": 100 }),
        json!({ "durationSecs": 100 }),
        json!({ "positionSecs": 10 }),
        json!({ "positionSecs": "10", "durationSecs": 100 }),
        json!({ "positionSecs": 10, "durationSecs": "100" }),
        json!({ "positionSecs": null, "durationSecs": 100 }),
    ] {
        let (status, response) = app.put("/api/media/1/watch-state", body.clone()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "body {body}");
        assert_eq!(response["error"], "bad_request", "body {body}");
    }
    assert_eq!(watch_row_count(&app.pool, 1).await, 0);
}

#[tokio::test]
async fn put_patch_missing_media_and_invalid_id() {
    let app = TestApp::new().await;

    let (status, body) = app
        .put(
            "/api/media/999/watch-state",
            json!({ "positionSecs": 10, "durationSecs": 100 }),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "not_found");

    let (status, body) = app
        .patch("/api/media/999/watch-state", json!({ "favorite": true }))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "not_found");

    let (status, body) = app
        .put(
            "/api/media/abc/watch-state",
            json!({ "positionSecs": 10, "durationSecs": 100 }),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"], "bad_request");
}

#[tokio::test]
async fn patch_favorite_persists_without_prior_row() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;

    let (status, body) = app
        .patch("/api/media/1/watch-state", json!({ "favorite": true }))
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["favorite"], true);
    assert_eq!(body["status"], "none");
    assert_eq!(body["positionSecs"], 0.0);
    assert_eq!(body["durationSecs"], Value::Null);
    assert_eq!(watch_row_count(&app.pool, 1).await, 1);

    let (status, body) = app.get("/api/media/1").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["watchState"]["favorite"], true);
    assert_eq!(body["watchStatus"], "none");
}

#[tokio::test]
async fn patch_status_and_favorite_on_existing_row() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;
    insert_watch_state(
        &app.pool,
        1,
        500.0,
        Some(1000.0),
        "watching",
        false,
        "2024-02-01 00:00:00",
    )
    .await;

    let (status, body) = app
        .patch("/api/media/1/watch-state", json!({ "favorite": true }))
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["favorite"], true);
    assert_eq!(body["status"], "watching");
    assert_eq!(body["positionSecs"], 500.0);
    assert_eq!(body["durationSecs"], 1000.0);

    let (status, body) = app
        .patch("/api/media/1/watch-state", json!({ "status": "dropped" }))
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["status"], "dropped");
    assert_eq!(body["favorite"], true);
    assert_eq!(body["positionSecs"], 500.0);

    let (status, body) = app
        .patch("/api/media/1/watch-state", json!({ "favorite": false }))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["favorite"], false);
    assert_eq!(body["status"], "dropped");
}

#[tokio::test]
async fn patch_status_none_deletes_row() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;
    insert_watch_state(
        &app.pool,
        1,
        500.0,
        Some(1000.0),
        "watching",
        true,
        "2024-02-01 00:00:00",
    )
    .await;

    let (status, body) = app
        .patch("/api/media/1/watch-state", json!({ "status": "none" }))
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["status"], "none");
    assert_eq!(body["positionSecs"], 0.0);
    assert_eq!(body["durationSecs"], Value::Null);
    assert_eq!(body["favorite"], false);
    assert_eq!(watch_row_count(&app.pool, 1).await, 0);
}

#[tokio::test]
async fn patch_status_none_with_favorite_keeps_favorite_row() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;
    insert_watch_state(
        &app.pool,
        1,
        500.0,
        Some(1000.0),
        "watching",
        false,
        "2024-02-01 00:00:00",
    )
    .await;

    let (status, body) = app
        .patch(
            "/api/media/1/watch-state",
            json!({ "status": "none", "favorite": true }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["status"], "none");
    assert_eq!(body["favorite"], true);
    assert_eq!(body["positionSecs"], 0.0);
    assert_eq!(body["durationSecs"], Value::Null);
    assert_eq!(watch_row_count(&app.pool, 1).await, 1);
}

#[tokio::test]
async fn patch_rejects_invalid_values() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;

    for body in [
        json!({ "status": "paused" }),
        json!({ "status": 123 }),
        json!({ "status": null }),
        json!({ "favorite": "yes" }),
        json!({ "favorite": null }),
    ] {
        let (status, response) = app.patch("/api/media/1/watch-state", body.clone()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "body {body}");
        assert_eq!(response["error"], "bad_request", "body {body}");
    }
    assert_eq!(watch_row_count(&app.pool, 1).await, 0);
}

#[tokio::test]
async fn continue_watching_includes_only_in_progress_available() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "In Progress")).await;
    insert_media(&app.pool, Seed::new(2, "movie", "Watched")).await;
    insert_media(&app.pool, Seed::new(3, "movie", "Almost Done")).await;
    insert_media(&app.pool, Seed::new(4, "movie", "Just Started")).await;
    insert_media(&app.pool, Seed::new(5, "movie", "No Duration")).await;
    insert_media(&app.pool, Seed::new(6, "movie", "Missing").unavailable()).await;

    insert_watch_state(
        &app.pool,
        1,
        50.0,
        Some(100.0),
        "watching",
        false,
        "2024-02-03 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        2,
        100.0,
        Some(100.0),
        "watched",
        false,
        "2024-02-06 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        3,
        96.0,
        Some(100.0),
        "watching",
        false,
        "2024-02-05 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        4,
        0.0,
        Some(100.0),
        "watching",
        false,
        "2024-02-04 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        5,
        50.0,
        None,
        "watching",
        false,
        "2024-02-02 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        6,
        50.0,
        Some(100.0),
        "watching",
        false,
        "2024-02-01 00:00:00",
    )
    .await;

    let (status, body) = app.get("/api/continue-watching").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(continue_ids(&body), vec![1]);

    let item = &body["items"][0];
    assert_eq!(item["media"]["id"], 1);
    assert_eq!(item["media"]["title"], "In Progress");
    assert_eq!(
        item["media"]["thumbnailUrl"],
        "/api/media/1/thumbnail?v=0-0"
    );
    assert_eq!(item["media"]["progressPct"], 50.0);
    assert_eq!(item["media"]["watchStatus"], "watching");
    assert_eq!(item["positionSecs"], 50.0);
    assert_eq!(item["durationSecs"], 100.0);
    assert_eq!(item["progressPct"], 50.0);
    assert_eq!(item["updatedAt"], "2024-02-03T00:00:00Z");
}

#[tokio::test]
async fn continue_watching_respects_limit_and_order() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Oldest")).await;
    insert_media(&app.pool, Seed::new(2, "movie", "Middle")).await;
    insert_media(&app.pool, Seed::new(3, "movie", "Newest")).await;

    insert_watch_state(
        &app.pool,
        1,
        10.0,
        Some(100.0),
        "watching",
        false,
        "2024-02-01 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        2,
        10.0,
        Some(100.0),
        "watching",
        false,
        "2024-02-02 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        3,
        10.0,
        Some(100.0),
        "watching",
        false,
        "2024-02-03 00:00:00",
    )
    .await;

    let (status, body) = app.get("/api/continue-watching").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(continue_ids(&body), vec![3, 2, 1]);

    let (status, body) = app.get("/api/continue-watching?limit=2").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(continue_ids(&body), vec![3, 2]);

    let (status, body) = app.get("/api/continue-watching?limit=1").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(continue_ids(&body), vec![3]);
}

#[tokio::test]
async fn continue_watching_rejects_invalid_query() {
    let app = TestApp::new().await;

    for uri in [
        "/api/continue-watching?limit=0",
        "/api/continue-watching?limit=51",
        "/api/continue-watching?limit=abc",
        "/api/continue-watching?excludeContainerIds=abc",
        "/api/continue-watching?excludeContainerIds=0",
    ] {
        let (status, body) = app.get(uri).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "uri {uri}");
        assert_eq!(body["error"], "bad_request", "uri {uri}");
    }

    let (status, body) = app.get("/api/continue-watching?limit=50").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["items"], json!([]));
}

#[tokio::test]
async fn continue_watching_expands_container_to_latest_watching_episode() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(10, "series", "Show").container()).await;
    insert_media(
        &app.pool,
        Seed::new(11, "series", "Episode 1").episode(1, 10),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(12, "series", "Episode 2").episode(2, 10),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(13, "series", "Episode 3").episode(3, 10),
    )
    .await;

    insert_watch_state(
        &app.pool,
        10,
        10.0,
        Some(1000.0),
        "watching",
        false,
        "2024-02-01 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        11,
        300.0,
        Some(1000.0),
        "watching",
        false,
        "2024-02-02 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        12,
        500.0,
        Some(1000.0),
        "watching",
        false,
        "2024-02-05 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        13,
        1000.0,
        Some(1000.0),
        "watched",
        false,
        "2024-02-06 00:00:00",
    )
    .await;

    let (status, body) = app.get("/api/continue-watching").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(continue_ids(&body), vec![12, 11]);

    let item = &body["items"][0];
    assert_eq!(item["media"]["id"], 12);
    assert_eq!(item["media"]["title"], "Episode 2");
    assert_eq!(item["media"]["parentId"], 10);
    assert_eq!(item["media"]["episodeNumber"], 2);
    assert_eq!(item["media"]["isContainer"], false);
    assert_eq!(
        item["media"]["thumbnailUrl"],
        "/api/media/12/thumbnail?v=0-0"
    );
    assert_eq!(item["positionSecs"], 500.0);
    assert_eq!(item["durationSecs"], 1000.0);
    assert_eq!(item["progressPct"], 50.0);
    assert_eq!(item["updatedAt"], "2024-02-05T00:00:00Z");
}

#[tokio::test]
async fn continue_watching_excludes_container_subtree() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(10, "series", "Parent").container()).await;
    insert_media(
        &app.pool,
        Seed::new(20, "series", "Child Container")
            .container()
            .child_of(10),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(21, "series", "Nested Episode").episode(1, 20),
    )
    .await;
    insert_media(&app.pool, Seed::new(30, "series", "Other Show").container()).await;
    insert_media(
        &app.pool,
        Seed::new(31, "series", "Other Episode").episode(1, 30),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(40, "movie", "Direct Movie").child_of(10),
    )
    .await;

    insert_watch_state(
        &app.pool,
        10,
        10.0,
        Some(1000.0),
        "watching",
        false,
        "2024-02-01 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        20,
        20.0,
        Some(1000.0),
        "watching",
        false,
        "2024-02-02 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        21,
        300.0,
        Some(1000.0),
        "watching",
        false,
        "2024-02-05 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        31,
        400.0,
        Some(1000.0),
        "watching",
        false,
        "2024-02-04 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        40,
        50.0,
        Some(1000.0),
        "watching",
        false,
        "2024-02-03 00:00:00",
    )
    .await;

    let (status, body) = app.get("/api/continue-watching").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(continue_ids(&body), vec![21, 31, 40]);

    let (status, body) = app
        .get("/api/continue-watching?excludeContainerIds=20&excludeContainerIds=20")
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(continue_ids(&body), vec![31, 40]);

    let (status, body) = app
        .get("/api/continue-watching?excludeContainerIds=10")
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(continue_ids(&body), vec![31]);
}

#[tokio::test]
async fn continue_watching_excludes_container_without_watching_episode() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(10, "series", "Show").container()).await;
    insert_media(
        &app.pool,
        Seed::new(11, "series", "Episode 1").episode(1, 10),
    )
    .await;
    insert_media(&app.pool, Seed::new(99, "series", "Other Show").container()).await;
    insert_media(
        &app.pool,
        Seed::new(20, "series", "Direct Episode").episode(1, 99),
    )
    .await;

    insert_watch_state(
        &app.pool,
        10,
        10.0,
        Some(1000.0),
        "watching",
        false,
        "2024-02-03 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        11,
        1000.0,
        Some(1000.0),
        "watched",
        false,
        "2024-02-04 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        20,
        100.0,
        Some(1000.0),
        "watching",
        false,
        "2024-02-02 00:00:00",
    )
    .await;

    let (status, body) = app.get("/api/continue-watching").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(continue_ids(&body), vec![20]);
}
