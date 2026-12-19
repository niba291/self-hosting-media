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
        sqlx::query(
            "INSERT INTO media (id, path, title, is_container, available, duration_secs) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(path)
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

mod artwork;
mod cache;
mod generation;
