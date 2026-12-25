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
            watch_library: false,
            scan_root: temp_base().join("media"),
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
    let base = std::env::temp_dir().join("selfhost-watch-tests");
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

    fn created(mut self, at: &str) -> Self {
        self.created_at = Some(at.to_string());
        self.updated_at = Some(at.to_string());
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

mod continue_watching;
mod patch;
mod put;
