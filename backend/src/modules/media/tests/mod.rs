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

    async fn patch(&self, uri: &str, body: Value) -> (StatusCode, Value) {
        self.request(Method::PATCH, uri, Some(body)).await
    }
}

fn temp_base() -> PathBuf {
    let base = std::env::temp_dir().join("selfhost-media-tests");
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
    path: String,
    kind: String,
    title: String,
    description: Option<String>,
    year: Option<i64>,
    episode_number: Option<i64>,
    season_number: Option<i64>,
    parent_id: Option<i64>,
    is_container: bool,
    available: bool,
    duration_secs: Option<f64>,
    size_bytes: Option<i64>,
    created_at: Option<String>,
    updated_at: Option<String>,
}

impl Seed {
    fn new(id: i64, kind: &str, title: &str) -> Self {
        Self {
            id,
            path: format!("{id}.mp4"),
            kind: kind.to_string(),
            title: title.to_string(),
            description: None,
            year: None,
            episode_number: None,
            season_number: None,
            parent_id: None,
            is_container: false,
            available: true,
            duration_secs: None,
            size_bytes: None,
            created_at: None,
            updated_at: None,
        }
    }

    fn description(mut self, description: &str) -> Self {
        self.description = Some(description.to_string());
        self
    }

    fn year(mut self, year: i64) -> Self {
        self.year = Some(year);
        self
    }

    fn episode(mut self, number: i64, parent_id: i64) -> Self {
        self.episode_number = Some(number);
        self.parent_id = Some(parent_id);
        self
    }

    fn season(mut self, number: i64) -> Self {
        self.season_number = Some(number);
        self
    }

    fn path(mut self, path: &str) -> Self {
        self.path = path.to_string();
        self
    }

    fn child_without_number(mut self, parent_id: i64) -> Self {
        self.parent_id = Some(parent_id);
        self
    }

    fn container(mut self) -> Self {
        self.is_container = true;
        self
    }

    fn unavailable(mut self) -> Self {
        self.available = false;
        self
    }

    fn duration(mut self, secs: f64) -> Self {
        self.duration_secs = Some(secs);
        self
    }

    fn size(mut self, bytes: i64) -> Self {
        self.size_bytes = Some(bytes);
        self
    }

    fn created(mut self, at: &str) -> Self {
        self.created_at = Some(at.to_string());
        self.updated_at = Some(at.to_string());
        self
    }

    fn updated(mut self, at: &str) -> Self {
        self.updated_at = Some(at.to_string());
        self
    }
}

async fn insert_media(pool: &SqlitePool, seed: Seed) {
    sqlx::query(
        "INSERT INTO media (id, path, title, description, year, episode_number, season_number, parent_id, is_container, available, duration_secs, size_bytes, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, COALESCE(?, datetime('now')), COALESCE(?, datetime('now')))",
    )
    .bind(seed.id)
    .bind(&seed.path)
    .bind(&seed.title)
    .bind(&seed.description)
    .bind(seed.year)
    .bind(seed.episode_number)
    .bind(seed.season_number)
    .bind(seed.parent_id)
    .bind(flag(seed.is_container))
    .bind(flag(seed.available))
    .bind(seed.duration_secs)
    .bind(seed.size_bytes)
    .bind(&seed.created_at)
    .bind(&seed.updated_at)
    .execute(pool)
    .await
    .expect("media seed should insert");
}

async fn insert_tag(pool: &SqlitePool, id: i64, name: &str) {
    sqlx::query("INSERT INTO tags (id, name) VALUES (?, ?)")
        .bind(id)
        .bind(name)
        .execute(pool)
        .await
        .expect("tag seed should insert");
}

async fn attach_tag(pool: &SqlitePool, media_id: i64, tag_id: i64) {
    sqlx::query("INSERT INTO media_tags (media_id, tag_id) VALUES (?, ?)")
        .bind(media_id)
        .bind(tag_id)
        .execute(pool)
        .await
        .expect("media tag seed should insert");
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

fn titles(value: &Value) -> Vec<String> {
    value["items"]
        .as_array()
        .expect("items should be an array")
        .iter()
        .map(|item| {
            item["title"]
                .as_str()
                .expect("item title should be a string")
                .to_string()
        })
        .collect()
}

fn sorted_ids(value: &Value) -> Vec<i64> {
    let mut ids: Vec<i64> = value["items"]
        .as_array()
        .expect("items should be an array")
        .iter()
        .map(|item| item["id"].as_i64().expect("item id should be a number"))
        .collect();
    ids.sort_unstable();
    ids
}

mod containers;
mod detail;
mod list;
mod metadata;
mod tags;
