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

#[tokio::test]
async fn import_creates_catalog_hierarchy_tags_and_artwork() {
    let env = TestEnv::new().await;
    create_sample_media(&env);
    env.write_json(&sample_document());

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["found"], 7);
    assert_eq!(body["created"], 7);
    assert_eq!(body["updated"], 0);
    assert_eq!(body["removed"], 0);
    assert_eq!(body["warnings"], 0);
    assert_eq!(body["errors"], 0);
    assert!(body["runId"].as_i64().unwrap_or(0) > 0);

    let collection_id = env.media_id("folders/overwatch/kiriko").await;
    let clip_id = env.media_id("folders/overwatch/kiriko/clip-01.mp4").await;
    let series_id = env.media_id("Series/Frieren").await;
    let episode_id = env
        .media_id("Series/Frieren/Season 1/Frieren.S01E01.mkv")
        .await;
    let movie_id = env.media_id("Movies/Dune.2021.mkv").await;
    let loose_id = env.media_id("Videos/loose.mp4").await;

    let (clip_parent, clip_kind, clip_duration, clip_size, clip_mtime, clip_available): (
        Option<i64>,
        String,
        Option<f64>,
        Option<i64>,
        Option<i64>,
        i64,
    ) = sqlx::query_as(
        "SELECT parent_id, kind, duration_secs, size_bytes, mtime, available FROM media WHERE id = ?",
    )
    .bind(clip_id)
    .fetch_one(&env.pool)
    .await
    .unwrap();
    assert_eq!(clip_parent, Some(collection_id));
    assert_eq!(clip_kind, "short");
    assert_eq!(clip_duration, Some(42.5));
    assert_eq!(clip_size, Some(b"clip-bytes".len() as i64));
    assert!(clip_mtime.is_some());
    assert_eq!(clip_available, 1);

    let (episode_parent, episode_season, episode_number): (Option<i64>, Option<i64>, Option<i64>) =
        sqlx::query_as("SELECT parent_id, season_number, episode_number FROM media WHERE id = ?")
            .bind(episode_id)
            .fetch_one(&env.pool)
            .await
            .unwrap();
    assert_eq!(episode_parent, Some(series_id));
    assert_eq!(episode_season, Some(1));
    assert_eq!(episode_number, Some(1));

    let (collection_poster, collection_banner): (Option<String>, Option<String>) =
        sqlx::query_as("SELECT thumbnail_path, banner_path FROM media WHERE id = ?")
            .bind(collection_id)
            .fetch_one(&env.pool)
            .await
            .unwrap();
    assert_eq!(
        collection_poster.as_deref(),
        Some("folders/overwatch/kiriko/poster.jpg")
    );
    assert_eq!(
        collection_banner.as_deref(),
        Some("folders/overwatch/kiriko/banner.jpg")
    );

    let series_poster: Option<String> =
        sqlx::query_scalar("SELECT thumbnail_path FROM media WHERE id = ?")
            .bind(series_id)
            .fetch_one(&env.pool)
            .await
            .unwrap();
    assert_eq!(series_poster.as_deref(), Some("Series/Frieren/poster.jpg"));

    assert_eq!(
        env.tags_of(clip_id).await,
        vec!["kiriko".to_string(), "overwatch".to_string()]
    );
    assert_eq!(env.tags_of(movie_id).await, vec!["sci-fi".to_string()]);

    let season_rows: Vec<i64> = sqlx::query_scalar(
        "SELECT season_number FROM seasons WHERE series_id = ? ORDER BY season_number",
    )
    .bind(series_id)
    .fetch_all(&env.pool)
    .await
    .unwrap();
    assert_eq!(season_rows, vec![0, 1]);

    let (movie_created_at, movie_rating_url, movie_description): (
        String,
        Option<String>,
        Option<String>,
    ) = sqlx::query_as("SELECT created_at, rating_url, description FROM media WHERE id = ?")
        .bind(movie_id)
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(movie_created_at, "2020-01-02T03:04:05Z");
    assert_eq!(
        movie_rating_url.as_deref(),
        Some("https://example.com/dune")
    );
    assert_eq!(
        movie_description.as_deref(),
        Some("Un duque, una especia y un imperio.")
    );

    let (status, body) = env.get("/api/library").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 4);

    let (status, body) = env.get(&format!("/api/library/{series_id}")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["episodeCount"], 2);
    assert_eq!(body["seasonCount"], 2);
    let seasons = body["seasons"].as_array().unwrap();
    assert_eq!(seasons.len(), 2);
    assert_eq!(seasons[0]["seasonNumber"], 1);
    assert_eq!(seasons[1]["seasonNumber"], 0);

    let (status, body) = env.get("/api/shorts").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 2);
    let mut short_ids: Vec<i64> = body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["id"].as_i64().unwrap())
        .collect();
    short_ids.sort_unstable();
    let mut expected_ids = vec![clip_id, loose_id];
    expected_ids.sort_unstable();
    assert_eq!(short_ids, expected_ids);

    let (status, body) = env.get("/api/tags").await;
    assert_eq!(status, StatusCode::OK);
    let tags = body["items"].as_array().unwrap();
    let fantasy = tags
        .iter()
        .find(|tag| tag["name"] == "fantasy")
        .expect("fantasy tag should exist");
    assert_eq!(fantasy["count"], 2);
    let overwatch = tags
        .iter()
        .find(|tag| tag["name"] == "overwatch")
        .expect("overwatch tag should exist");
    assert_eq!(overwatch["count"], 2);
}

#[tokio::test]
async fn missing_paths_are_unavailable_with_warnings() {
    let env = TestEnv::new().await;
    env.file("Movies/exists.mp4", b"video");
    env.write_json(&json!({
        "version": 1,
        "items": [
            { "path": "Movies/exists.mp4", "kind": "movie", "title": "Exists" },
            { "path": "Movies/missing.mp4", "kind": "movie", "title": "Missing" },
            {
                "path": "Series/Missing",
                "kind": "series",
                "title": "Missing Show",
                "isContainer": true
            }
        ]
    }));

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["found"], 3);
    assert_eq!(body["created"], 3);
    assert_eq!(body["warnings"], 2);
    assert_eq!(body["errors"], 0);
    assert!(
        body["message"]
            .as_str()
            .is_some_and(|message| message.contains("2"))
    );

    for path in ["Movies/missing.mp4", "Series/Missing"] {
        let id = env.media_id(path).await;
        let available: i64 = sqlx::query_scalar("SELECT available FROM media WHERE id = ?")
            .bind(id)
            .fetch_one(&env.pool)
            .await
            .unwrap();
        assert_eq!(available, 0, "{path}");
        let (status, body) = env.get(&format!("/api/media/{id}")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["available"], false);
    }

    let existing_id = env.media_id("Movies/exists.mp4").await;
    let available: i64 = sqlx::query_scalar("SELECT available FROM media WHERE id = ?")
        .bind(existing_id)
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(available, 1);
}

#[tokio::test]
async fn second_import_preserves_ids_created_at_and_watch_state() {
    let env = TestEnv::new().await;
    create_sample_media(&env);
    env.write_json(&sample_document());
    let (status, _) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK);

    let clip_id = env.media_id("folders/overwatch/kiriko/clip-01.mp4").await;
    let series_id = env.media_id("Series/Frieren").await;
    let clip_created_at: String = sqlx::query_scalar("SELECT created_at FROM media WHERE id = ?")
        .bind(clip_id)
        .fetch_one(&env.pool)
        .await
        .unwrap();
    let movie_id = env.media_id("Movies/Dune.2021.mkv").await;
    let movie_created_at: String = sqlx::query_scalar("SELECT created_at FROM media WHERE id = ?")
        .bind(movie_id)
        .fetch_one(&env.pool)
        .await
        .unwrap();

    let (status, body) = env
        .request(
            Method::PUT,
            &format!("/api/media/{clip_id}/watch-state"),
            Some(json!({ "positionSecs": 10.0, "durationSecs": 42.5 })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "watching");

    let (status, body) = env.get("/api/continue-watching").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["items"][0]["media"]["id"], clip_id);

    let mut updated = sample_document();
    let items = updated["items"].as_array_mut().unwrap();
    for item in items.iter_mut() {
        match item["path"].as_str().unwrap() {
            "folders/overwatch/kiriko/clip-01.mp4" => {
                item["title"] = json!("Clip Renombrado");
                item["durationSecs"] = json!(50.0);
                item["tags"] = json!(["new-tag", "overwatch"]);
            }
            "Series/Frieren/Season 1/Frieren.S01E01.mkv" => {
                item["seasonNumber"] = json!(2);
                item["episodeNumber"] = json!(5);
            }
            "Movies/Dune.2021.mkv" => {
                item["addedAt"] = json!("2026-12-15T10:00:00Z");
            }
            _ => {}
        }
    }
    items.retain(|item| item["path"] != "Series/Frieren/Season 1/Frieren.S01E00.mkv");
    env.write_json(&updated);

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["found"], 6);
    assert_eq!(body["created"], 0);
    assert_eq!(body["updated"], 6);
    assert_eq!(body["removed"], 1);

    let (status, body) = env.get(&format!("/api/media/{clip_id}")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["id"], clip_id);
    assert_eq!(body["title"], "Clip Renombrado");
    assert_eq!(body["durationSecs"], 50.0);
    assert_eq!(body["tags"], json!(["new-tag", "overwatch"]));
    assert_eq!(body["watchState"]["positionSecs"], 10.0);
    assert_eq!(body["watchState"]["status"], "watching");

    let created_after: String = sqlx::query_scalar("SELECT created_at FROM media WHERE id = ?")
        .bind(clip_id)
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(created_after, clip_created_at);

    let (status, body) = env.get("/api/continue-watching").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["items"][0]["media"]["id"], clip_id);

    let movie_created_after: String =
        sqlx::query_scalar("SELECT created_at FROM media WHERE id = ?")
            .bind(movie_id)
            .fetch_one(&env.pool)
            .await
            .unwrap();
    assert_eq!(movie_created_after, movie_created_at);

    let season_rows: Vec<i64> = sqlx::query_scalar(
        "SELECT season_number FROM seasons WHERE series_id = ? ORDER BY season_number",
    )
    .bind(series_id)
    .fetch_all(&env.pool)
    .await
    .unwrap();
    assert_eq!(season_rows, vec![2]);

    let removed_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media WHERE path = ?")
        .bind("Series/Frieren/Season 1/Frieren.S01E00.mkv")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(removed_count, 0);

    let run_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM import_runs")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(run_count, 2);
    let hashes: Vec<String> = sqlx::query_scalar("SELECT json_hash FROM import_runs ORDER BY id")
        .fetch_all(&env.pool)
        .await
        .unwrap();
    assert_eq!(hashes.len(), 2);
    assert_ne!(hashes[0], hashes[1]);
    assert_eq!(hashes[0].len(), 64);
}

#[tokio::test]
async fn removing_items_deletes_rows_and_empty_items_clear_library() {
    let env = TestEnv::new().await;
    create_sample_media(&env);
    env.write_json(&sample_document());
    let (status, _) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK);

    let movie_id = env.media_id("Movies/Dune.2021.mkv").await;
    let (status, _) = env
        .request(
            Method::PUT,
            &format!("/api/media/{movie_id}/watch-state"),
            Some(json!({ "positionSecs": 30.0, "durationSecs": 100.0 })),
        )
        .await;
    assert_eq!(status, StatusCode::OK);

    let mut remove_movie = sample_document();
    remove_movie["items"]
        .as_array_mut()
        .unwrap()
        .retain(|item| item["path"] != "Movies/Dune.2021.mkv");
    env.write_json(&remove_movie);

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["removed"], 1);
    assert_eq!(body["found"], 6);

    let movie_rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media WHERE id = ?")
        .bind(movie_id)
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(movie_rows, 0);
    let movie_watch_rows: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM watch_state WHERE media_id = ?")
            .bind(movie_id)
            .fetch_one(&env.pool)
            .await
            .unwrap();
    assert_eq!(movie_watch_rows, 0);

    env.write_json(&json!({ "version": 1, "items": [] }));
    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["found"], 0);
    assert_eq!(body["created"], 0);
    assert_eq!(body["updated"], 0);
    assert_eq!(body["removed"], 6);

    for table in ["media", "media_tags", "watch_state", "seasons"] {
        let count: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) FROM {table}"))
            .fetch_one(&env.pool)
            .await
            .unwrap();
        assert_eq!(count, 0, "{table}");
    }

    let (status, body) = env.get("/api/library").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 0);
}

#[tokio::test]
async fn invalid_json_leaves_database_untouched_and_reports_error() {
    let env = TestEnv::new().await;
    create_sample_media(&env);
    env.write_json(&sample_document());
    let (status, first) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK);
    let first_run_id = first["runId"].as_i64().unwrap();

    let media_before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    let runs_before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM import_runs")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    let tags_before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media_tags")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    let seasons_before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM seasons")
        .fetch_one(&env.pool)
        .await
        .unwrap();

    for bad in [
        "{ not json",
        r#"{"version":2,"items":[]}"#,
        r#"{"version":1,"items":[{"path":"a.mp4","kind":"movie","title":"A"},{"path":"a.mp4","kind":"movie","title":"B"}]}"#,
    ] {
        env.write_raw(bad);
        let (status, body) = env.post("/api/import").await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{bad}");
        assert_eq!(body["error"], "bad_request");
    }

    let media_after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    let runs_after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM import_runs")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    let tags_after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media_tags")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    let seasons_after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM seasons")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(media_after, media_before);
    assert_eq!(runs_after, runs_before);
    assert_eq!(tags_after, tags_before);
    assert_eq!(seasons_after, seasons_before);

    let (status, body) = env.get("/api/import/status").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["running"], false);
    assert_eq!(body["lastRun"]["id"], first_run_id);
    assert!(
        body["lastError"].as_str().is_some_and(
            |message| message.contains("duplicate path") || message.contains("invalid")
        )
    );

    std::fs::remove_file(&env.json_path).unwrap();
    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"], "bad_request");
    let runs_after_missing: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM import_runs")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(runs_after_missing, runs_before);
}

#[tokio::test]
async fn concurrent_import_returns_conflict() {
    let env = TestEnv::new().await;
    create_sample_media(&env);
    env.write_json(&sample_document());

    let guard = env
        .state
        .import_runtime()
        .try_start()
        .expect("test should acquire import guard");

    let (status, body) = env.get("/api/import/status").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["running"], true);

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"], "conflict");

    drop(guard);
    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["created"], 7);
}

#[tokio::test]
async fn clears_thumbnail_cache_when_configured() {
    let env = TestEnv::new().await;
    create_sample_media(&env);
    env.write_json(&sample_document());
    std::fs::write(env.cache.join("stale.jpg"), b"stale").unwrap();
    std::fs::create_dir_all(env.cache.join("nested")).unwrap();
    std::fs::write(env.cache.join("nested/also.jpg"), b"stale").unwrap();

    let (status, _) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK);
    assert!(!env.cache.join("stale.jpg").exists());
    assert!(!env.cache.join("nested").exists());

    let env_keep = TestEnv::with_clear_cache(false).await;
    create_sample_media(&env_keep);
    env_keep.write_json(&sample_document());
    std::fs::write(env_keep.cache.join("keep.jpg"), b"keep").unwrap();
    let (status, _) = env_keep.post("/api/import").await;
    assert_eq!(status, StatusCode::OK);
    assert!(env_keep.cache.join("keep.jpg").exists());
}

#[tokio::test]
async fn import_status_and_removed_endpoints() {
    let env = TestEnv::new().await;
    create_sample_media(&env);
    env.write_json(&sample_document());

    let (status, body) = env.get("/api/import/status").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["running"], false);
    assert_eq!(body["lastRun"], Value::Null);
    assert_eq!(body["lastError"], Value::Null);

    for (method, uri) in [
        (Method::POST, "/api/scan"),
        (Method::GET, "/api/scan/status"),
        (Method::POST, "/api/scan/status"),
    ] {
        let (status, body) = env.request(method, uri, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(body["error"], "not_found");
    }

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let (status, body) = env.get("/api/import/status").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["running"], false);
    assert_eq!(body["lastError"], Value::Null);
    assert_eq!(body["lastRun"]["found"], 7);
    assert_eq!(body["lastRun"]["created"], 7);
    assert_eq!(body["lastRun"]["status"], "ok");
    assert_eq!(body["lastRun"]["errors"], 0);
    assert_eq!(body["lastRun"]["jsonHash"].as_str().unwrap().len(), 64);

    let movie_id = env.media_id("Movies/Dune.2021.mkv").await;
    let (status, body) = env
        .request(
            Method::PATCH,
            &format!("/api/media/{movie_id}"),
            Some(json!({ "title": "Changed" })),
        )
        .await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(body["error"], "method_not_allowed");

    let (status, body) = env
        .request(Method::DELETE, &format!("/api/media/{movie_id}"), None)
        .await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(body["error"], "method_not_allowed");

    let (status, body) = env.get(&format!("/api/media/{movie_id}")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["title"], "Dune");
}

#[tokio::test]
async fn expand_children_direct_lists_only_direct_videos() {
    let env = TestEnv::new().await;
    env.file("Collections/Direct/alpha.mp4", b"alpha");
    env.file("Collections/Direct/beta.MKV", b"beta");
    env.file("Collections/Direct/cover.jpg", b"cover");
    env.file("Collections/Direct/Sub/gamma.mp4", b"gamma");
    env.write_json(&json!({
        "version": 1,
        "items": [{
            "path": "Collections/Direct",
            "kind": "video",
            "title": "Direct",
            "isContainer": true,
            "expandChildren": "direct",
            "tags": ["collection", "overwatch"]
        }]
    }));

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["found"], 3);
    assert_eq!(body["created"], 3);
    assert_eq!(body["expanded"], 2);
    assert_eq!(body["warnings"], 0);

    let collection_id = env.media_id("Collections/Direct").await;
    let alpha_id = env.media_id("Collections/Direct/alpha.mp4").await;
    let beta_id = env.media_id("Collections/Direct/beta.MKV").await;
    let alpha_parent: Option<i64> = sqlx::query_scalar("SELECT parent_id FROM media WHERE id = ?")
        .bind(alpha_id)
        .fetch_one(&env.pool)
        .await
        .unwrap();
    let beta_parent: Option<i64> = sqlx::query_scalar("SELECT parent_id FROM media WHERE id = ?")
        .bind(beta_id)
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(alpha_parent, Some(collection_id));
    assert_eq!(beta_parent, Some(collection_id));

    let nested_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media WHERE path = ?")
        .bind("Collections/Direct/Sub/gamma.mp4")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(nested_count, 0);

    let (status, body) = env.get("/api/import/status").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["lastRun"]["found"], 3);
    assert_eq!(body["lastRun"]["expanded"], 2);
}

#[tokio::test]
async fn expand_children_recursive_skips_explicit_nested_containers() {
    let env = TestEnv::new().await;
    env.file("Collections/Recursive/top.mp4", b"top");
    env.file("Collections/Recursive/Sub/deep.webm", b"deep");
    env.file("Collections/Recursive/Keep/nested.mp4", b"nested");
    env.write_json(&json!({
        "version": 1,
        "items": [
            {
                "path": "Collections/Recursive",
                "kind": "video",
                "title": "Recursive",
                "isContainer": true,
                "expandChildren": "recursive"
            },
            {
                "path": "Collections/Recursive/Keep",
                "kind": "video",
                "title": "Keep",
                "isContainer": true,
                "parentPath": "Collections/Recursive"
            }
        ]
    }));

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["found"], 5);
    assert_eq!(body["created"], 5);
    assert_eq!(body["expanded"], 3);
    assert_eq!(body["warnings"], 0);

    env.media_id("Collections/Recursive/top.mp4").await;
    env.media_id("Collections/Recursive/Sub/deep.webm").await;
    let keep_id = env.media_id("Collections/Recursive/Keep").await;
    let nested_id = env.media_id("Collections/Recursive/Keep/nested.mp4").await;
    let nested_parent: Option<i64> = sqlx::query_scalar("SELECT parent_id FROM media WHERE id = ?")
        .bind(nested_id)
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(nested_parent, Some(keep_id));
}

#[tokio::test]
async fn expanded_children_inherit_kind_tags_and_build_title() {
    let env = TestEnv::new().await;
    env.file("Collections/Inherited/My_Clip.Name.mp4", b"clip");
    env.write_json(&json!({
        "version": 1,
        "items": [{
            "path": "Collections/Inherited",
            "kind": "short",
            "title": "Inherited",
            "isContainer": true,
            "expandChildren": "direct",
            "tags": ["Alpha", "beta"]
        }]
    }));

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let child_id = env.media_id("Collections/Inherited/My_Clip.Name.mp4").await;
    let parent_id = env.media_id("Collections/Inherited").await;

    type ChildRow = (
        String,
        String,
        Option<i64>,
        i64,
        Option<i64>,
        Option<i64>,
        Option<i64>,
        Option<f64>,
        Option<String>,
        Option<String>,
        i64,
        Option<String>,
        Option<String>,
    );

    let (
        kind,
        title,
        parent,
        is_container,
        season,
        episode,
        year,
        duration,
        description,
        rating_url,
        nsfw,
        thumbnail_path,
        banner_path,
    ): ChildRow = sqlx::query_as(
        "SELECT kind, title, parent_id, is_container, season_number, episode_number, year, \
         duration_secs, description, rating_url, nsfw, thumbnail_path, banner_path \
         FROM media WHERE id = ?",
    )
    .bind(child_id)
    .fetch_one(&env.pool)
    .await
    .unwrap();

    assert_eq!(kind, "short");
    assert_eq!(title, "My Clip Name");
    assert_eq!(parent, Some(parent_id));
    assert_eq!(is_container, 0);
    assert_eq!(season, None);
    assert_eq!(episode, None);
    assert_eq!(year, None);
    assert_eq!(duration, None);
    assert_eq!(description, None);
    assert_eq!(rating_url, None);
    assert_eq!(nsfw, 0);
    assert_eq!(thumbnail_path, None);
    assert_eq!(banner_path, None);
    assert_eq!(
        env.tags_of(child_id).await,
        vec!["Alpha".to_string(), "beta".to_string()]
    );
}

#[tokio::test]
async fn explicit_item_wins_over_expanded_file() {
    let env = TestEnv::new().await;
    env.file("Collections/Explicit/alpha.mp4", b"alpha");
    env.file("Collections/Explicit/beta.mp4", b"beta");
    env.write_json(&json!({
        "version": 1,
        "items": [
            {
                "path": "Collections/Explicit",
                "kind": "video",
                "title": "Explicit",
                "isContainer": true,
                "expandChildren": "recursive",
                "tags": ["root"]
            },
            {
                "path": "Collections/Explicit/alpha.mp4",
                "kind": "short",
                "title": "Custom Alpha",
                "parentPath": "Collections/Explicit",
                "tags": ["custom"]
            }
        ]
    }));

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["found"], 3);
    assert_eq!(body["created"], 3);
    assert_eq!(body["expanded"], 1);

    let alpha_id = env.media_id("Collections/Explicit/alpha.mp4").await;
    let beta_id = env.media_id("Collections/Explicit/beta.mp4").await;
    let (alpha_kind, alpha_title): (String, String) =
        sqlx::query_as("SELECT kind, title FROM media WHERE id = ?")
            .bind(alpha_id)
            .fetch_one(&env.pool)
            .await
            .unwrap();
    let (beta_kind, beta_title): (String, String) =
        sqlx::query_as("SELECT kind, title FROM media WHERE id = ?")
            .bind(beta_id)
            .fetch_one(&env.pool)
            .await
            .unwrap();
    assert_eq!(alpha_kind, "short");
    assert_eq!(alpha_title, "Custom Alpha");
    assert_eq!(env.tags_of(alpha_id).await, vec!["custom".to_string()]);
    assert_eq!(beta_kind, "video");
    assert_eq!(beta_title, "beta");
    assert_eq!(env.tags_of(beta_id).await, vec!["root".to_string()]);
}

#[tokio::test]
async fn expansion_ignores_hidden_and_temporary_entries() {
    let env = TestEnv::new().await;
    env.file("Collections/Ignored/ok.mp4", b"ok");
    env.file("Collections/Ignored/OTHER.MOV", b"other");
    env.file("Collections/Ignored/.hidden.mp4", b"hidden");
    env.file("Collections/Ignored/@eaDir/inside.mp4", b"inside");
    env.file("Collections/Ignored/#recycle/inside.mp4", b"inside");
    env.file("Collections/Ignored/.hidden-dir/inside.mp4", b"inside");
    env.file("Collections/Ignored/broken.part", b"part");
    env.file("Collections/Ignored/broken.tmp", b"tmp");
    env.file("Collections/Ignored/broken.!qb", b"qb");
    env.file("Collections/Ignored/image.jpg", b"image");
    env.write_json(&json!({
        "version": 1,
        "items": [{
            "path": "Collections/Ignored",
            "kind": "video",
            "title": "Ignored",
            "isContainer": true,
            "expandChildren": "recursive"
        }]
    }));

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["found"], 3);
    assert_eq!(body["expanded"], 2);

    env.media_id("Collections/Ignored/ok.mp4").await;
    env.media_id("Collections/Ignored/OTHER.MOV").await;
    for ignored in [
        "Collections/Ignored/.hidden.mp4",
        "Collections/Ignored/@eaDir/inside.mp4",
        "Collections/Ignored/#recycle/inside.mp4",
        "Collections/Ignored/.hidden-dir/inside.mp4",
        "Collections/Ignored/broken.part",
        "Collections/Ignored/broken.tmp",
        "Collections/Ignored/broken.!qb",
        "Collections/Ignored/image.jpg",
    ] {
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media WHERE path = ?")
            .bind(ignored)
            .fetch_one(&env.pool)
            .await
            .unwrap();
        assert_eq!(count, 0, "{ignored}");
    }
}

#[tokio::test]
async fn invalid_expand_children_leaves_database_untouched() {
    let env = TestEnv::new().await;
    env.file("Collections/Valid/clip.mp4", b"clip");
    env.write_json(&json!({
        "version": 1,
        "items": [{
            "path": "Collections/Valid",
            "kind": "video",
            "title": "Valid",
            "isContainer": true,
            "expandChildren": "direct"
        }]
    }));
    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let media_before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    let runs_before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM import_runs")
        .fetch_one(&env.pool)
        .await
        .unwrap();

    for bad in [
        json!({
            "version": 1,
            "items": [{
                "path": "Collections/Valid",
                "kind": "video",
                "title": "No Container",
                "expandChildren": "direct"
            }]
        }),
        json!({
            "version": 1,
            "items": [{
                "path": "Collections/Valid",
                "kind": "series",
                "title": "Wrong Kind",
                "isContainer": true,
                "expandChildren": "direct"
            }]
        }),
        json!({
            "version": 1,
            "items": [{
                "path": "Collections/Valid",
                "kind": "video",
                "title": "Wrong Value",
                "isContainer": true,
                "expandChildren": "all"
            }]
        }),
    ] {
        env.write_json(&bad);
        let (status, body) = env.post("/api/import").await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{bad}");
        assert_eq!(body["error"], "bad_request");
    }

    let media_after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    let runs_after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM import_runs")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(media_after, media_before);
    assert_eq!(runs_after, runs_before);
}

#[tokio::test]
async fn missing_expanded_container_reports_only_container_warning() {
    let env = TestEnv::new().await;
    env.write_json(&json!({
        "version": 1,
        "items": [{
            "path": "Collections/Missing",
            "kind": "video",
            "title": "Missing",
            "isContainer": true,
            "expandChildren": "direct"
        }]
    }));

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["found"], 1);
    assert_eq!(body["expanded"], 0);
    assert_eq!(body["warnings"], 1);

    let id = env.media_id("Collections/Missing").await;
    let available: i64 = sqlx::query_scalar("SELECT available FROM media WHERE id = ?")
        .bind(id)
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(available, 0);
}

#[tokio::test]
async fn second_import_preserves_expanded_child_ids_and_watch_state() {
    let env = TestEnv::new().await;
    env.file("Collections/Watch/clip.mp4", b"clip");
    env.write_json(&json!({
        "version": 1,
        "items": [{
            "path": "Collections/Watch",
            "kind": "video",
            "title": "Watch",
            "isContainer": true,
            "expandChildren": "direct"
        }]
    }));

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["expanded"], 1);
    let child_id = env.media_id("Collections/Watch/clip.mp4").await;

    let (status, body) = env
        .request(
            Method::PUT,
            &format!("/api/media/{child_id}/watch-state"),
            Some(json!({ "positionSecs": 10.0, "durationSecs": 100.0 })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["found"], 2);
    assert_eq!(body["created"], 0);
    assert_eq!(body["updated"], 2);
    assert_eq!(body["expanded"], 1);

    let same_id = env.media_id("Collections/Watch/clip.mp4").await;
    assert_eq!(same_id, child_id);
    let (status, body) = env.get(&format!("/api/media/{child_id}")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["watchState"]["positionSecs"], 10.0);
    assert_eq!(body["watchState"]["status"], "watching");
}

#[cfg(unix)]
#[tokio::test]
async fn expansion_follows_symlinked_container_outside_library_base() {
    use std::os::unix::fs::symlink;

    let env = TestEnv::new().await;
    let real_dir = env.dir.join("real-kiriko");
    std::fs::create_dir_all(&real_dir).unwrap();
    std::fs::write(real_dir.join("clip.mp4"), b"clip").unwrap();
    symlink(&real_dir, env.root.join("folders-link")).unwrap();
    env.write_json(&json!({
        "version": 1,
        "items": [{
            "path": "folders-link",
            "kind": "video",
            "title": "Kiriko",
            "isContainer": true,
            "expandChildren": "direct"
        }]
    }));

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["found"], 2);
    assert_eq!(body["expanded"], 1);
    assert_eq!(body["warnings"], 0);

    let child_id = env.media_id("folders-link/clip.mp4").await;
    let available: i64 = sqlx::query_scalar("SELECT available FROM media WHERE id = ?")
        .bind(child_id)
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(available, 1);
}

#[cfg(unix)]
#[tokio::test]
async fn expansion_includes_symlinked_files_and_dirs_outside_library_base() {
    use std::os::unix::fs::symlink;

    let env = TestEnv::new().await;
    let pool_dir = env.dir.join("pool");
    std::fs::create_dir_all(&pool_dir).unwrap();
    std::fs::write(pool_dir.join("real.mp4"), b"real").unwrap();
    let sub_dir = env.dir.join("pool-sub");
    std::fs::create_dir_all(&sub_dir).unwrap();
    std::fs::write(sub_dir.join("deep.mp4"), b"deep").unwrap();

    env.dir("Collections/Linked");
    symlink(
        pool_dir.join("real.mp4"),
        env.root.join("Collections/Linked/linked.mp4"),
    )
    .unwrap();
    symlink(
        env.dir.join("pool/missing.mp4"),
        env.root.join("Collections/Linked/broken.mp4"),
    )
    .unwrap();
    symlink(&sub_dir, env.root.join("Collections/Linked/sub")).unwrap();

    env.write_json(&json!({
        "version": 1,
        "items": [{
            "path": "Collections/Linked",
            "kind": "video",
            "title": "Linked",
            "isContainer": true,
            "expandChildren": "recursive"
        }]
    }));

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["found"], 3);
    assert_eq!(body["created"], 3);
    assert_eq!(body["expanded"], 2);
    assert_eq!(body["warnings"], 0);

    for path in [
        "Collections/Linked/linked.mp4",
        "Collections/Linked/sub/deep.mp4",
    ] {
        let id = env.media_id(path).await;
        let available: i64 = sqlx::query_scalar("SELECT available FROM media WHERE id = ?")
            .bind(id)
            .fetch_one(&env.pool)
            .await
            .unwrap();
        assert_eq!(available, 1, "{path}");
    }

    let broken_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media WHERE path = ?")
        .bind("Collections/Linked/broken.mp4")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(broken_count, 0);
}

#[tokio::test]
async fn expansion_uses_absolute_container_path_as_is() {
    let env = TestEnv::new().await;
    let outside_dir = env.dir.join("srv-data/folders/game-h");
    std::fs::create_dir_all(&outside_dir).unwrap();
    std::fs::write(outside_dir.join("clip.mp4"), b"clip").unwrap();
    let container_path = outside_dir.to_string_lossy().replace('\\', "/");
    env.write_json(&json!({
        "version": 1,
        "items": [{
            "path": container_path.clone(),
            "kind": "video",
            "title": "game-h",
            "isContainer": true,
            "expandChildren": "direct"
        }]
    }));

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["found"], 2);
    assert_eq!(body["expanded"], 1);
    assert_eq!(body["warnings"], 0);

    let child_path = format!("{container_path}/clip.mp4");
    let child_id = env.media_id(&child_path).await;
    let available: i64 = sqlx::query_scalar("SELECT available FROM media WHERE id = ?")
        .bind(child_id)
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(available, 1);
}

#[tokio::test]
async fn containers_expand_recursively_without_expand_children() {
    let env = TestEnv::new().await;
    env.file("folders/game-h/top.mp4", b"top");
    env.file("folders/game-h/sub/deep.mp4", b"deep");
    env.file("Series/Show/episode.mkv", b"episode");
    env.write_json(&json!({
        "version": 1,
        "items": [
            {
                "path": "folders/game-h",
                "kind": "video",
                "title": "game-h",
                "isContainer": true
            },
            {
                "path": "Series/Show",
                "kind": "series",
                "title": "Show",
                "isContainer": true
            }
        ]
    }));

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["found"], 4);
    assert_eq!(body["created"], 4);
    assert_eq!(body["expanded"], 2);
    assert_eq!(body["warnings"], 0);

    env.media_id("folders/game-h/top.mp4").await;
    env.media_id("folders/game-h/sub/deep.mp4").await;

    let series_child_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media WHERE path = ?")
        .bind("Series/Show/episode.mkv")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(series_child_count, 0);
}

#[tokio::test]
async fn scan_root_generates_catalog_without_library_json() {
    let scan_root = std::env::temp_dir().join(format!(
        "selfhost-scan-root-{}-{}",
        std::process::id(),
        NEXT_DIR.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(scan_root.join("game-h/sub")).unwrap();
    std::fs::write(scan_root.join("game-h/clip.mp4"), b"clip").unwrap();
    std::fs::write(scan_root.join("game-h/sub/deep.mp4"), b"deep").unwrap();
    std::fs::create_dir_all(scan_root.join("overwatch/kiriko")).unwrap();
    std::fs::write(scan_root.join("overwatch/kiriko/clip.mp4"), b"clip").unwrap();

    let env = TestEnv::with_scan_root(scan_root.clone()).await;
    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["found"], 7);
    assert_eq!(body["expanded"], 3);
    assert_eq!(body["warnings"], 0);

    let root_text = scan_root.to_string_lossy().replace('\\', "/");
    let child_id = env.media_id(&format!("{root_text}/game-h/clip.mp4")).await;
    let available: i64 = sqlx::query_scalar("SELECT available FROM media WHERE id = ?")
        .bind(child_id)
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(available, 1);
    let deep_id = env
        .media_id(&format!("{root_text}/game-h/sub/deep.mp4"))
        .await;
    let parent_id = env.media_id(&format!("{root_text}/game-h/sub")).await;
    let deep_parent: Option<i64> = sqlx::query_scalar("SELECT parent_id FROM media WHERE id = ?")
        .bind(deep_id)
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(deep_parent, Some(parent_id));

    std::fs::remove_dir_all(&scan_root).unwrap();
}
