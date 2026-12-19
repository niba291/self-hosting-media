use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use tower::ServiceExt;

use crate::app;
use crate::config::Config;
use crate::state::AppState;

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct TestEnv {
    dir: PathBuf,
    root: PathBuf,
    cache: PathBuf,
    json_path: PathBuf,
    pool: SqlitePool,
    state: AppState,
    router: Router,
}

impl TestEnv {
    async fn new() -> Self {
        Self::with_clear_cache(true).await
    }

    async fn with_scan_root(scan_root: PathBuf) -> Self {
        Self::with_options(true, Some(scan_root)).await
    }

    async fn with_clear_cache(clear_thumb_cache_on_import: bool) -> Self {
        Self::with_options(clear_thumb_cache_on_import, None).await
    }

    async fn with_options(clear_thumb_cache_on_import: bool, scan_root: Option<PathBuf>) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "selfhost-import-test-{}-{}",
            std::process::id(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        let root = dir.join("media");
        let cache = dir.join("thumbs");
        let json_path = root.join("library.json");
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
                library_json_path: json_path.clone(),
                watch_library: false,
                scan_root,
                import_on_startup: false,
                clear_thumb_cache_on_import,
                thumb_width: 320,
                thumb_cache_limit_bytes: 64 * 1024 * 1024,
                thumb_concurrency: 2,
                thumb_timeout: Duration::from_secs(10),
            }),
            pool.clone(),
        );
        let router = app::create_app(state.clone());

        Self {
            dir,
            root,
            cache,
            json_path,
            pool,
            state,
            router,
        }
    }

    fn file(&self, relative: &str, bytes: &[u8]) {
        let path = self.root.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, bytes).unwrap();
    }

    fn dir(&self, relative: &str) {
        std::fs::create_dir_all(self.root.join(relative)).unwrap();
    }

    fn write_json(&self, value: &Value) {
        if let Some(parent) = self.json_path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(&self.json_path, value.to_string()).unwrap();
    }

    fn write_raw(&self, raw: &str) {
        std::fs::write(&self.json_path, raw).unwrap();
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

    async fn post(&self, uri: &str) -> (StatusCode, Value) {
        self.request(Method::POST, uri, None).await
    }

    async fn media_id(&self, path: &str) -> i64 {
        sqlx::query_scalar("SELECT id FROM media WHERE path = ?")
            .bind(path)
            .fetch_one(&self.pool)
            .await
            .expect("media row should exist")
    }

    async fn tags_of(&self, media_id: i64) -> Vec<String> {
        sqlx::query_scalar(
            "SELECT t.name FROM media_tags mt JOIN tags t ON t.id = mt.tag_id \
             WHERE mt.media_id = ? ORDER BY t.name COLLATE NOCASE ASC, t.name ASC",
        )
        .bind(media_id)
        .fetch_all(&self.pool)
        .await
        .expect("tags should load")
    }
}

impl Drop for TestEnv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn create_sample_media(env: &TestEnv) {
    env.dir("folders/overwatch/kiriko");
    env.file("folders/overwatch/kiriko/clip-01.mp4", b"clip-bytes");
    env.file("folders/overwatch/kiriko/poster.jpg", b"poster");
    env.file("folders/overwatch/kiriko/banner.jpg", b"banner");
    env.dir("Series/Frieren");
    env.dir("Series/Frieren/Season 1");
    env.file("Series/Frieren/Season 1/Frieren.S01E01.mkv", b"episode");
    env.file("Series/Frieren/Season 1/Frieren.S01E00.mkv", b"special");
    env.file("Series/Frieren/poster.jpg", b"series-poster");
    env.file("Movies/Dune.2021.mkv", b"movie-bytes");
    env.file("Videos/loose.mp4", b"video-bytes");
}

fn sample_document() -> Value {
    json!({
        "version": 1,
        "items": [
            {
                "path": "folders/overwatch/kiriko",
                "kind": "video",
                "title": "Kiriko",
                "isContainer": true,
                "tags": ["overwatch", "kiriko"],
                "posterPath": "folders/overwatch/kiriko/poster.jpg",
                "bannerPath": "folders/overwatch/kiriko/banner.jpg"
            },
            {
                "path": "folders/overwatch/kiriko/clip-01.mp4",
                "parentPath": "folders/overwatch/kiriko",
                "kind": "short",
                "title": "Clip 01",
                "durationSecs": 42.5,
                "tags": ["overwatch", "kiriko"],
                "description": "Clip corto de prueba"
            },
            {
                "path": "Series/Frieren",
                "kind": "series",
                "title": "Frieren",
                "isContainer": true,
                "year": 2023,
                "tags": ["fantasy"],
                "posterPath": "Series/Frieren/poster.jpg"
            },
            {
                "path": "Series/Frieren/Season 1/Frieren.S01E01.mkv",
                "parentPath": "Series/Frieren",
                "kind": "series",
                "title": "El viaje",
                "seasonNumber": 1,
                "episodeNumber": 1,
                "durationSecs": 1440,
                "tags": ["fantasy"]
            },
            {
                "path": "Series/Frieren/Season 1/Frieren.S01E00.mkv",
                "parentPath": "Series/Frieren",
                "kind": "series",
                "title": "Especial",
                "seasonNumber": 0,
                "episodeNumber": 0,
                "durationSecs": 120
            },
            {
                "path": "Movies/Dune.2021.mkv",
                "kind": "movie",
                "title": "Dune",
                "year": 2021,
                "description": "Un duque, una especia y un imperio.",
                "ratingUrl": "https://example.com/dune",
                "tags": ["sci-fi"],
                "addedAt": "2020-01-02T03:04:05Z"
            },
            {
                "path": "Videos/loose.mp4",
                "kind": "video",
                "title": "Loose",
                "tags": ["misc"]
            }
        ]
    })
}

mod catalog;
mod expansion;
mod scan;
