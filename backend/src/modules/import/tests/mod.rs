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
use crate::core::error::AppError;
use crate::modules::import::models::ImportResult;
use crate::modules::import::run_import;
use crate::state::AppState;

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct TestEnv {
    dir: PathBuf,
    root: PathBuf,
    cache: PathBuf,
    pool: SqlitePool,
    state: AppState,
    router: Router,
}

impl TestEnv {
    async fn new() -> Self {
        Self::with_options(true, None).await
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
        let cache = dir.join("thumbs");
        std::fs::create_dir_all(&cache).unwrap();
        let root = match scan_root {
            Some(scan_root) => scan_root,
            None => {
                let root = dir.join("media");
                std::fs::create_dir_all(&root).unwrap();
                root
            }
        };

        let database_url = format!("sqlite://{}?mode=rwc", dir.join("library.db").display());
        let pool = crate::core::db::connect(&database_url).await.unwrap();
        crate::core::db::migrate(&pool).await.unwrap();

        let state = AppState::new(
            Arc::new(Config {
                bind_addr: "127.0.0.1:0".parse().unwrap(),
                database_url,
                thumb_cache_dir: cache.clone(),
                watch_library: false,
                scan_root: root.clone(),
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
            pool,
            state,
            router,
        }
    }

    fn path(&self, relative: &str) -> String {
        self.root
            .join(relative)
            .to_string_lossy()
            .replace('\\', "/")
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

    async fn import(&self) -> Result<ImportResult, AppError> {
        run_import(&self.state).await
    }

    async fn media_id(&self, relative: &str) -> i64 {
        let path = self.path(relative);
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
    env.dir("folders/tag-main/tag-1");
    env.file("folders/tag-main/tag-1/clip-01.mp4", b"clip-bytes");
    env.file("folders/tag-main/tag-1/poster.jpg", b"poster");
    env.file("folders/tag-main/tag-1/banner.jpg", b"banner");
    env.dir("collection-a/Show");
    env.dir("collection-a/Show/Season 1");
    env.file("collection-a/Show/Season 1/Episode.S01E01.mkv", b"episode");
    env.file("collection-a/Show/Season 1/Episode.S01E00.mkv", b"special");
    env.file("collection-a/Show/poster.jpg", b"series-poster");
    env.file("collection-b/Movie.2021.mkv", b"movie-bytes");
    env.file("collection-c/loose.mp4", b"video-bytes");
}

mod catalog;
mod scan;
