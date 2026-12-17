use std::collections::HashSet;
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

    async fn get(&self, uri: &str) -> (StatusCode, Value) {
        let response = self
            .router
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::GET)
                    .uri(uri)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::empty())
                    .expect("request should build"),
            )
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
}

fn temp_base() -> PathBuf {
    let base = PathBuf::from("/tmp/opencode/b4-shorts-tests");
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
    duration_secs: Option<f64>,
    created_at: Option<String>,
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
            duration_secs: Some(30.0),
            created_at: None,
        }
    }

    fn duration(mut self, secs: f64) -> Self {
        self.duration_secs = Some(secs);
        self
    }

    fn without_duration(mut self) -> Self {
        self.duration_secs = None;
        self
    }

    fn container(mut self) -> Self {
        self.is_container = true;
        self
    }

    fn child_of(mut self, parent_id: i64) -> Self {
        self.parent_id = Some(parent_id);
        self
    }

    fn unavailable(mut self) -> Self {
        self.available = false;
        self
    }

    fn created(mut self, at: &str) -> Self {
        self.created_at = Some(at.to_string());
        self
    }
}

async fn insert_media(pool: &SqlitePool, seed: Seed) {
    sqlx::query(
        "INSERT INTO media (id, path, title, available, is_container, parent_id, duration_secs, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, COALESCE(?, datetime('now')), COALESCE(?, datetime('now')))",
    )
    .bind(seed.id)
    .bind(format!("{}.mp4", seed.id))
    .bind(&seed.title)
    .bind(flag(seed.available))
    .bind(flag(seed.is_container))
    .bind(seed.parent_id)
    .bind(seed.duration_secs)
    .bind(&seed.created_at)
    .bind(&seed.created_at)
    .execute(pool)
    .await
    .expect("media seed should insert");
}

async fn insert_watch_state(
    pool: &SqlitePool,
    media_id: i64,
    position: f64,
    duration: f64,
    status: &str,
) {
    sqlx::query(
        "INSERT INTO watch_state (media_id, position_secs, duration_secs, status, favorite, updated_at) VALUES (?, ?, ?, ?, 0, datetime('now'))",
    )
    .bind(media_id)
    .bind(position)
    .bind(duration)
    .bind(status)
    .execute(pool)
    .await
    .expect("watch state seed should insert");
}

fn item_ids(value: &Value) -> Vec<i64> {
    value["items"]
        .as_array()
        .expect("items should be an array")
        .iter()
        .map(|item| item["id"].as_i64().expect("item id"))
        .collect()
}

#[tokio::test]
async fn shorts_lists_available_shorts_and_videos_in_default_order() {
    let app = TestApp::new().await;
    insert_media(
        &app.pool,
        Seed::new(1, "short", "First").created("2024-01-01 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(2, "short", "Second").created("2024-01-03 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(3, "short", "Third").created("2024-01-03 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(4, "movie", "A Movie")
            .without_duration()
            .created("2024-01-04 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(5, "short", "Missing")
            .unavailable()
            .created("2024-01-05 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(6, "video", "Clip")
            .duration(120.0)
            .created("2024-01-06 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(7, "video", "Collection")
            .container()
            .created("2024-01-07 00:00:00"),
    )
    .await;
    insert_watch_state(&app.pool, 2, 30.0, 60.0, "watching").await;

    let (status, body) = app.get("/api/shorts").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["total"], 4);
    assert_eq!(body["page"], 1);
    assert_eq!(body["pageSize"], 10);
    assert_eq!(body["hasMore"], false);
    assert_eq!(item_ids(&body), vec![6, 3, 2, 1]);

    let first = &body["items"][0];
    assert_eq!(first["durationSecs"], 120.0);
    assert_eq!(first["thumbnailUrl"], "/api/media/6/thumbnail?v=0-0");
    assert_eq!(first["tags"], json!([]));

    let second = &body["items"][2];
    assert_eq!(second["progressPct"], 50.0);
    assert_eq!(second["watchStatus"], "watching");
}

#[tokio::test]
async fn shorts_respects_duration_boundary_and_eligibility() {
    let app = TestApp::new().await;
    insert_media(
        &app.pool,
        Seed::new(1, "short", "Under Limit")
            .duration(479.0)
            .created("2024-01-01 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(2, "short", "At Limit")
            .duration(480.0)
            .created("2024-01-02 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(3, "video", "Long")
            .duration(600.0)
            .created("2024-01-03 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(4, "short", "No Duration")
            .without_duration()
            .created("2024-01-04 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(5, "short", "Unavailable")
            .duration(30.0)
            .unavailable()
            .created("2024-01-05 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(6, "video", "Container")
            .duration(30.0)
            .container()
            .created("2024-01-06 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(7, "video", "Included Video")
            .duration(120.0)
            .created("2023-12-31 00:00:00"),
    )
    .await;

    let (status, body) = app.get("/api/shorts").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 2);
    assert_eq!(item_ids(&body), vec![1, 7]);
}

#[tokio::test]
async fn shorts_excludes_container_subtree() {
    let app = TestApp::new().await;
    insert_media(
        &app.pool,
        Seed::new(10, "video", "short")
            .container()
            .created("2024-01-01 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(20, "video", "overwatch")
            .container()
            .child_of(10)
            .created("2024-01-02 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(21, "short", "Kiriko")
            .child_of(20)
            .created("2024-01-03 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(22, "short", "Apex")
            .child_of(10)
            .created("2024-01-04 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(30, "video", "anime")
            .container()
            .created("2024-01-05 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(31, "short", "Anime Clip")
            .child_of(30)
            .created("2024-01-06 00:00:00"),
    )
    .await;

    let (status, body) = app.get("/api/shorts?excludeContainerIds=20").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["total"], 2);
    assert_eq!(item_ids(&body), vec![31, 22]);

    let (status, body) = app
        .get("/api/shorts?excludeContainerIds=10&excludeContainerIds=10")
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["total"], 1);
    assert_eq!(item_ids(&body), vec![31]);

    let (status, body) = app
        .get("/api/shorts?excludeContainerIds=20&seed=feed-42&page=1&pageSize=10")
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["total"], 2);
    assert_eq!(item_ids(&body), vec![31, 22]);
}

#[tokio::test]
async fn shorts_paginate_with_total_and_has_more() {
    let app = TestApp::new().await;
    for index in 1..=5 {
        insert_media(
            &app.pool,
            Seed::new(index, "short", &format!("Short {index}"))
                .created(&format!("2024-01-0{index} 00:00:00")),
        )
        .await;
    }

    let (status, body) = app.get("/api/shorts?pageSize=2&page=1").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 5);
    assert_eq!(body["hasMore"], true);
    assert_eq!(item_ids(&body), vec![5, 4]);

    let (status, body) = app.get("/api/shorts?pageSize=2&page=3").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 5);
    assert_eq!(body["hasMore"], false);
    assert_eq!(item_ids(&body), vec![1]);

    let (status, body) = app.get("/api/shorts?pageSize=2&page=4").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["hasMore"], false);
    assert_eq!(item_ids(&body), Vec::<i64>::new());

    let (status, body) = app.get("/api/shorts?pageSize=30").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(item_ids(&body).len(), 5);
}

#[tokio::test]
async fn shorts_rejects_invalid_query() {
    let app = TestApp::new().await;

    for uri in [
        "/api/shorts?page=0",
        "/api/shorts?page=-1",
        "/api/shorts?page=abc",
        "/api/shorts?pageSize=0",
        "/api/shorts?pageSize=31",
        "/api/shorts?pageSize=xyz",
        "/api/shorts?excludeContainerIds=abc",
        "/api/shorts?excludeContainerIds=0",
        "/api/shorts?excludeContainerIds=-5",
    ] {
        let (status, body) = app.get(uri).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "uri {uri}");
        assert_eq!(body["error"], "bad_request", "uri {uri}");
    }
}

#[tokio::test]
async fn shorts_seed_is_stable_and_pages_do_not_overlap() {
    let app = TestApp::new().await;
    for index in 1..=6 {
        insert_media(
            &app.pool,
            Seed::new(index, "short", &format!("Short {index}"))
                .created(&format!("2024-01-0{index} 00:00:00")),
        )
        .await;
    }

    let (status, first_page) = app.get("/api/shorts?seed=feed-42&pageSize=2&page=1").await;
    assert_eq!(status, StatusCode::OK, "body {first_page}");
    assert_eq!(first_page["total"], 6);
    assert_eq!(first_page["hasMore"], true);

    let (status, repeated) = app.get("/api/shorts?seed=feed-42&pageSize=2&page=1").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(item_ids(&repeated), item_ids(&first_page));

    let (status, second_page) = app.get("/api/shorts?seed=feed-42&pageSize=2&page=2").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(second_page["hasMore"], true);

    let (status, third_page) = app.get("/api/shorts?seed=feed-42&pageSize=2&page=3").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(third_page["hasMore"], false);

    let first_ids = item_ids(&first_page);
    let second_ids = item_ids(&second_page);
    let third_ids = item_ids(&third_page);

    let mut union: HashSet<i64> = HashSet::new();
    for id in first_ids
        .iter()
        .chain(second_ids.iter())
        .chain(third_ids.iter())
    {
        assert!(union.insert(*id), "duplicate id {id} across seeded pages");
    }
    assert_eq!(union, HashSet::from([1, 2, 3, 4, 5, 6]));

    let (status, full) = app.get("/api/shorts?seed=feed-42&pageSize=6&page=1").await;
    assert_eq!(status, StatusCode::OK);
    let mut expected = first_ids.clone();
    expected.extend(second_ids.iter().copied());
    expected.extend(third_ids.iter().copied());
    assert_eq!(item_ids(&full), expected);
}

#[tokio::test]
async fn shorts_seed_differs_from_default_order_for_feed_data() {
    let app = TestApp::new().await;
    for index in 1..=6 {
        insert_media(
            &app.pool,
            Seed::new(index, "short", &format!("Short {index}"))
                .created(&format!("2024-01-0{index} 00:00:00")),
        )
        .await;
    }

    let (status, seeded) = app.get("/api/shorts?seed=another-seed&pageSize=6").await;
    assert_eq!(status, StatusCode::OK);
    let seeded_ids = item_ids(&seeded);
    assert_eq!(seeded_ids.len(), 6);

    let mut sorted = seeded_ids.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, vec![1, 2, 3, 4, 5, 6]);
}
