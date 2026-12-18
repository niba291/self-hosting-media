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
}

fn temp_base() -> PathBuf {
    let base = PathBuf::from("/tmp/opencode/b1-media-tests");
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

#[tokio::test]
async fn list_filters_by_tag_and_query() {
    let app = TestApp::new().await;
    insert_media(
        &app.pool,
        Seed::new(1, "movie", "Fantasy Movie")
            .description("A dragon tale")
            .created("2024-01-01 00:00:01"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(2, "series", "Anime Fantasy")
            .description("Magic school")
            .created("2024-01-01 00:00:02"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(3, "movie", "Fantasy Three")
            .description("Third fantasy")
            .created("2024-01-01 00:00:03"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(4, "series", "Fantasy Series").created("2024-01-01 00:00:04"),
    )
    .await;

    insert_tag(&app.pool, 1, "fantasy").await;
    insert_tag(&app.pool, 2, "drama").await;
    for id in [1, 2, 3] {
        attach_tag(&app.pool, id, 1).await;
    }
    attach_tag(&app.pool, 1, 2).await;
    attach_tag(&app.pool, 3, 2).await;
    attach_tag(&app.pool, 4, 2).await;

    let (status, body) = app.get("/api/media?tag=fantasy&q=FANTASY").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 3);
    assert_eq!(sorted_ids(&body), vec![1, 2, 3]);

    let (status, body) = app.get("/api/media?tag=fantasy&tag=drama").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 2);
    assert_eq!(sorted_ids(&body), vec![1, 3]);

    let (status, body) = app.get("/api/media?q=dragon").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 1);
    assert_eq!(sorted_ids(&body), vec![1]);

    let (status, body) = app.get("/api/media?parentId=abc").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"], "bad_request");
}

#[tokio::test]
async fn list_paginates_with_total_and_has_more() {
    let app = TestApp::new().await;
    for index in 1..=5 {
        insert_media(
            &app.pool,
            Seed::new(index, "movie", &format!("Movie {index}"))
                .created(&format!("2024-01-0{index} 00:00:00")),
        )
        .await;
    }

    let (status, body) = app.get("/api/media?pageSize=2&page=1").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 5);
    assert_eq!(body["page"], 1);
    assert_eq!(body["pageSize"], 2);
    assert_eq!(body["hasMore"], true);
    assert_eq!(body["items"].as_array().expect("items").len(), 2);
    assert_eq!(titles(&body), vec!["Movie 5", "Movie 4"]);

    let (status, body) = app.get("/api/media?pageSize=2&page=3").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 5);
    assert_eq!(body["hasMore"], false);
    assert_eq!(titles(&body), vec!["Movie 1"]);

    let (status, body) = app.get("/api/media?pageSize=2&page=4").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 5);
    assert_eq!(body["hasMore"], false);
    assert_eq!(body["items"].as_array().expect("items").len(), 0);

    let (status, body) = app.get("/api/media?pageSize=100").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["pageSize"], 100);

    for uri in [
        "/api/media?page=0",
        "/api/media?pageSize=0",
        "/api/media?pageSize=101",
    ] {
        let (status, body) = app.get(uri).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "uri {uri}");
        assert_eq!(body["error"], "bad_request", "uri {uri}");
    }
}

#[tokio::test]
async fn list_orders_by_title_year_added_and_last_watched() {
    let app = TestApp::new().await;
    insert_media(
        &app.pool,
        Seed::new(1, "movie", "alpha")
            .year(2020)
            .created("2024-01-01 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(2, "movie", "Beta")
            .year(1999)
            .created("2024-01-02 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(3, "movie", "gamma").created("2024-01-03 00:00:00"),
    )
    .await;

    let (_, body) = app.get("/api/media").await;
    assert_eq!(titles(&body), vec!["gamma", "Beta", "alpha"]);

    let (_, body) = app.get("/api/media?sort=title&order=asc").await;
    assert_eq!(titles(&body), vec!["alpha", "Beta", "gamma"]);

    let (_, body) = app.get("/api/media?sort=title&order=desc").await;
    assert_eq!(titles(&body), vec!["gamma", "Beta", "alpha"]);

    let (_, body) = app.get("/api/media?sort=year&order=asc").await;
    assert_eq!(titles(&body), vec!["Beta", "alpha", "gamma"]);

    let (_, body) = app.get("/api/media?sort=year&order=desc").await;
    assert_eq!(titles(&body), vec!["alpha", "Beta", "gamma"]);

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
        3,
        10.0,
        Some(100.0),
        "watching",
        false,
        "2024-02-03 00:00:00",
    )
    .await;

    let (_, body) = app.get("/api/media?sort=lastWatched&order=desc").await;
    assert_eq!(titles(&body), vec!["gamma", "alpha", "Beta"]);

    let (_, body) = app.get("/api/media?sort=lastWatched&order=asc").await;
    assert_eq!(titles(&body), vec!["alpha", "gamma", "Beta"]);
}

#[tokio::test]
async fn list_rejects_invalid_filter_values() {
    let app = TestApp::new().await;
    for uri in [
        "/api/media?status=paused",
        "/api/media?sort=rating",
        "/api/media?order=sideways",
        "/api/media?favorite=perhaps",
        "/api/media?includeContainers=maybe",
        "/api/media?parentId=abc",
    ] {
        let (status, body) = app.get(uri).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "uri {uri}");
        assert_eq!(body["error"], "bad_request", "uri {uri}");
    }
}

#[tokio::test]
async fn list_treats_like_wildcards_literally() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "100% Real")).await;
    insert_media(&app.pool, Seed::new(2, "movie", "100X Real")).await;
    insert_media(&app.pool, Seed::new(3, "movie", "a_b")).await;
    insert_media(&app.pool, Seed::new(4, "movie", "axb")).await;

    let (status, body) = app.get("/api/media?q=100%25").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sorted_ids(&body), vec![1]);

    let (status, body) = app.get("/api/media?q=%25").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sorted_ids(&body), vec![1]);

    let (status, body) = app.get("/api/media?q=a_b").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sorted_ids(&body), vec![3]);

    let (status, body) = app.get("/api/media?q=real").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sorted_ids(&body), vec![1, 2]);
}

#[tokio::test]
async fn list_filters_by_status_and_favorite() {
    let app = TestApp::new().await;
    for id in 1..=3 {
        insert_media(
            &app.pool,
            Seed::new(id, "movie", &format!("Movie {id}"))
                .created(&format!("2024-01-0{id} 00:00:00")),
        )
        .await;
    }
    insert_watch_state(
        &app.pool,
        1,
        20.0,
        Some(100.0),
        "watching",
        true,
        "2024-02-01 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        2,
        100.0,
        Some(100.0),
        "watched",
        false,
        "2024-02-02 00:00:00",
    )
    .await;

    let (_, body) = app.get("/api/media?status=watching").await;
    assert_eq!(sorted_ids(&body), vec![1]);

    let (_, body) = app.get("/api/media?status=watched").await;
    assert_eq!(sorted_ids(&body), vec![2]);

    let (_, body) = app.get("/api/media?favorite=true").await;
    assert_eq!(sorted_ids(&body), vec![1]);

    let (_, body) = app.get("/api/media?favorite=false").await;
    assert_eq!(sorted_ids(&body), vec![2, 3]);
}

#[tokio::test]
async fn list_keeps_unavailable_rows_and_can_hide_containers() {
    let app = TestApp::new().await;
    insert_media(
        &app.pool,
        Seed::new(1, "movie", "Missing Movie")
            .unavailable()
            .created("2024-01-01 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(2, "series", "Show")
            .container()
            .created("2024-01-02 00:00:00"),
    )
    .await;

    let (status, body) = app.get("/api/media").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 2);
    assert_eq!(titles(&body), vec!["Show", "Missing Movie"]);
    let unavailable = body["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|item| item["id"] == 1)
        .expect("unavailable item should be listed");
    assert_eq!(unavailable["available"], false);
    assert_eq!(unavailable["thumbnailUrl"], "/api/media/1/thumbnail?v=0-0");

    let (status, body) = app.get("/api/media?includeContainers=false").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 1);
    assert_eq!(sorted_ids(&body), vec![1]);

    let (status, body) = app.get("/api/media/1").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["available"], false);
}

#[tokio::test]
async fn detail_includes_episodes_tags_watch_state_and_progress() {
    let app = TestApp::new().await;
    insert_media(
        &app.pool,
        Seed::new(10, "series", "Show")
            .container()
            .description("A long show")
            .duration(0.0)
            .size(1234)
            .created("2024-01-01 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(11, "series", "Episode 1")
            .episode(1, 10)
            .duration(1200.0)
            .created("2024-01-02 00:00:00")
            .updated("2024-01-05 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(12, "series", "Special").child_without_number(10),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(13, "series", "Episode 2").episode(2, 10),
    )
    .await;

    insert_tag(&app.pool, 1, "fantasy").await;
    insert_tag(&app.pool, 2, "drama").await;
    attach_tag(&app.pool, 10, 1).await;
    attach_tag(&app.pool, 10, 2).await;
    attach_tag(&app.pool, 11, 1).await;

    insert_watch_state(
        &app.pool,
        10,
        50.0,
        Some(200.0),
        "watching",
        true,
        "2024-05-01 10:00:00",
    )
    .await;

    let (status, body) = app.get("/api/media/10").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["id"], 10);
    assert_eq!(body["title"], "Show");
    assert_eq!(body["isContainer"], true);
    assert_eq!(body["thumbnailUrl"], "/api/media/10/thumbnail?v=0-1234");
    assert_eq!(body["posterUrl"], "/api/media/10/thumbnail?v=0-1234");
    assert_eq!(body["backdropUrl"], "/api/media/10/banner?v=0-1234");
    assert_eq!(body["bannerUrl"], "/api/media/10/banner");
    assert_eq!(body["episodeCount"], 3);
    assert_eq!(body["seasonCount"], 1);
    assert_eq!(body["description"], "A long show");
    assert_eq!(body["path"], "10.mp4");
    assert_eq!(body["ratingUrl"], Value::Null);
    assert_eq!(body["sizeBytes"], 1234);
    assert_eq!(body["tags"], json!(["drama", "fantasy"]));
    assert_eq!(body["progressPct"], 25.0);
    assert_eq!(body["watchStatus"], "watching");
    assert_eq!(body["favorite"], true);
    assert_eq!(body["watchState"]["positionSecs"], 50.0);
    assert_eq!(body["watchState"]["durationSecs"], 200.0);
    assert_eq!(body["watchState"]["status"], "watching");
    assert_eq!(body["watchState"]["favorite"], true);
    assert_eq!(body["watchState"]["updatedAt"], "2024-05-01T10:00:00Z");

    let episodes = body["episodes"].as_array().expect("episodes");
    let episode_ids: Vec<i64> = episodes
        .iter()
        .map(|episode| episode["id"].as_i64().expect("episode id"))
        .collect();
    assert_eq!(episode_ids, vec![11, 13, 12]);
    assert_eq!(episodes[0]["thumbnailUrl"], "/api/media/11/thumbnail?v=0-0");
    assert_eq!(episodes[0]["tags"], json!(["fantasy"]));
    assert!(episodes[0]["watchState"].is_null());
    assert_eq!(episodes[0]["progressPct"], 0.0);
    assert_eq!(episodes[0]["watchStatus"], "none");
    assert_eq!(episodes[0]["parentTitle"], "Show");
    assert_eq!(episodes[0]["episodeCount"], Value::Null);

    let seasons = body["seasons"].as_array().expect("seasons");
    assert_eq!(seasons.len(), 1);
    assert_eq!(seasons[0]["seasonNumber"], 1);
    assert_eq!(
        seasons[0]["episodes"]
            .as_array()
            .expect("season episodes")
            .iter()
            .map(|episode| episode["id"].as_i64().expect("episode id"))
            .collect::<Vec<_>>(),
        vec![11, 13, 12]
    );

    let (status, body) = app.get("/api/media/11").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["bannerUrl"], "/api/media/11/banner");
    assert_eq!(body["thumbnailUrl"], "/api/media/11/thumbnail?v=0-0");
    assert_eq!(body["episodes"], json!([]));
    assert_eq!(body["watchState"]["positionSecs"], 0.0);
    assert_eq!(body["watchState"]["durationSecs"], Value::Null);
    assert_eq!(body["watchState"]["status"], "none");
    assert_eq!(body["watchState"]["favorite"], false);
    assert_eq!(body["watchState"]["updatedAt"], "2024-01-05T00:00:00Z");
}

#[tokio::test]
async fn detail_returns_404_and_invalid_id_returns_400() {
    let app = TestApp::new().await;

    let (status, body) = app.get("/api/media/999").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "not_found");

    let (status, body) = app.get("/api/media/abc").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"], "bad_request");
}

#[tokio::test]
async fn library_includes_all_top_level_entities() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;
    insert_media(&app.pool, Seed::new(2, "short", "Clip")).await;
    insert_media(&app.pool, Seed::new(3, "video", "Loose Video")).await;
    insert_media(&app.pool, Seed::new(10, "series", "Show").container()).await;
    insert_media(&app.pool, Seed::new(11, "series", "Ep").episode(1, 10)).await;

    let (status, body) = app.get("/api/library").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 4);
    assert_eq!(sorted_ids(&body), vec![1, 2, 3, 10]);
}

#[tokio::test]
async fn library_folder_filter_returns_matching_top_level_entities() {
    let app = TestApp::new().await;
    insert_media(
        &app.pool,
        Seed::new(1, "movie", "Dune").path("folders/peliculas/Dune.2021/Dune.mkv"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(10, "series", "Show")
            .container()
            .path("folders/series/Show"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(11, "series", "Ep")
            .episode(1, 10)
            .path("folders/series/Show/ep1.mkv"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(2, "short", "Clip").path("folders/shorts/clip.mp4"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(3, "video", "Long").path("folders/videos/misc/long.mp4"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(4, "video", "Loose").path("folders/loose.mp4"),
    )
    .await;
    insert_media(&app.pool, Seed::new(5, "movie", "Root").path("root.mp4")).await;

    let (status, body) = app.get("/api/library?folder=folders/series").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sorted_ids(&body), vec![10]);

    let (status, body) = app.get("/api/library?folder=__root__").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sorted_ids(&body), vec![5]);

    let (status, body) = app.get("/api/library?folder=folders").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sorted_ids(&body), vec![4]);

    let (status, body) = app.get("/api/library?folder=folders/peliculas").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sorted_ids(&body), vec![1]);
}

#[tokio::test]
async fn tags_endpoint_returns_counts_ordered() {
    let app = TestApp::new().await;
    for id in 1..=3 {
        insert_media(&app.pool, Seed::new(id, "movie", &format!("Movie {id}"))).await;
    }

    insert_tag(&app.pool, 1, "fantasy").await;
    insert_tag(&app.pool, 2, "drama").await;
    insert_tag(&app.pool, 3, "action").await;
    insert_tag(&app.pool, 4, "alpha").await;
    insert_tag(&app.pool, 5, "beta").await;
    insert_tag(&app.pool, 6, "unused").await;

    for media_id in [1, 2, 3] {
        attach_tag(&app.pool, media_id, 1).await;
    }
    attach_tag(&app.pool, 1, 2).await;
    for media_id in [1, 2] {
        attach_tag(&app.pool, media_id, 3).await;
    }
    attach_tag(&app.pool, 1, 4).await;
    attach_tag(&app.pool, 1, 5).await;

    let (status, body) = app.get("/api/tags").await;
    assert_eq!(status, StatusCode::OK);
    let items = body["items"].as_array().expect("tag items");
    let names: Vec<&str> = items
        .iter()
        .map(|item| item["name"].as_str().expect("tag name"))
        .collect();
    assert_eq!(names, vec!["fantasy", "action", "alpha", "beta", "drama"]);

    let counts: Vec<i64> = items
        .iter()
        .map(|item| item["count"].as_i64().expect("tag count"))
        .collect();
    assert_eq!(counts, vec![3, 2, 1, 1, 1]);
    assert!(items.iter().all(|item| item["id"].is_i64()));
}

#[tokio::test]
async fn tags_endpoint_filters_by_favorite() {
    let app = TestApp::new().await;
    for id in 1..=3 {
        insert_media(&app.pool, Seed::new(id, "movie", &format!("Movie {id}"))).await;
    }

    insert_tag(&app.pool, 1, "shared").await;
    insert_tag(&app.pool, 2, "faved").await;
    insert_tag(&app.pool, 3, "unfaved").await;
    insert_tag(&app.pool, 4, "unused").await;

    attach_tag(&app.pool, 1, 1).await;
    attach_tag(&app.pool, 1, 2).await;
    attach_tag(&app.pool, 2, 1).await;
    attach_tag(&app.pool, 3, 2).await;
    attach_tag(&app.pool, 3, 3).await;

    insert_watch_state(
        &app.pool,
        1,
        0.0,
        None,
        "none",
        true,
        "2026-01-01T00:00:00Z",
    )
    .await;
    insert_watch_state(
        &app.pool,
        2,
        20.0,
        Some(100.0),
        "watching",
        true,
        "2026-01-02T00:00:00Z",
    )
    .await;
    insert_watch_state(
        &app.pool,
        3,
        0.0,
        None,
        "none",
        false,
        "2026-01-03T00:00:00Z",
    )
    .await;

    let (status, body) = app.get("/api/tags?favorite=true").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    let items = body["items"].as_array().expect("tag items");
    let tags: Vec<(&str, i64)> = items
        .iter()
        .map(|item| {
            (
                item["name"].as_str().expect("tag name"),
                item["count"].as_i64().expect("tag count"),
            )
        })
        .collect();
    assert_eq!(tags, vec![("shared", 2), ("faved", 1)]);

    let (status, body) = app.get("/api/tags?favorite=false").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    let items = body["items"].as_array().expect("tag items");
    let tags: Vec<(&str, i64)> = items
        .iter()
        .map(|item| {
            (
                item["name"].as_str().expect("tag name"),
                item["count"].as_i64().expect("tag count"),
            )
        })
        .collect();
    assert_eq!(tags, vec![("faved", 1), ("unfaved", 1)]);

    let (status, body) = app.get("/api/tags?favorite=maybe").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "body {body}");
    assert_eq!(body["error"], "bad_request");
}

#[tokio::test]
async fn tags_endpoint_filters_by_container_kind() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;
    insert_media(&app.pool, Seed::new(10, "series", "Show").container()).await;
    insert_tag(&app.pool, 1, "show").await;
    insert_tag(&app.pool, 2, "movie").await;
    attach_tag(&app.pool, 1, 2).await;
    attach_tag(&app.pool, 10, 1).await;

    insert_watch_state(
        &app.pool,
        1,
        0.0,
        None,
        "none",
        true,
        "2026-01-01T00:00:00Z",
    )
    .await;
    insert_watch_state(
        &app.pool,
        10,
        0.0,
        None,
        "none",
        true,
        "2026-01-02T00:00:00Z",
    )
    .await;

    let (status, body) = app
        .get("/api/tags?favorite=true&includeContainers=false")
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    let items = body["items"].as_array().expect("tag items");
    let tags: Vec<&str> = items
        .iter()
        .map(|item| item["name"].as_str().expect("tag name"))
        .collect();
    assert_eq!(tags, vec!["movie"]);

    let (status, body) = app.get("/api/tags?favorite=true&onlyContainers=true").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    let items = body["items"].as_array().expect("tag items");
    let tags: Vec<&str> = items
        .iter()
        .map(|item| item["name"].as_str().expect("tag name"))
        .collect();
    assert_eq!(tags, vec!["show"]);

    let (status, body) = app.get("/api/tags?includeContainers=maybe").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "body {body}");
    assert_eq!(body["error"], "bad_request");
}

#[tokio::test]
async fn containers_lists_hierarchy_and_exclusion_hides_subtree_only() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Root Video")).await;
    insert_media(&app.pool, Seed::new(10, "video", "short").container()).await;
    insert_media(
        &app.pool,
        Seed::new(20, "video", "overwatch")
            .container()
            .child_without_number(10),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(21, "video", "kiriko")
            .container()
            .child_without_number(20),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(22, "video", "tracer")
            .container()
            .child_without_number(20),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(23, "video", "Kiriko Short").child_without_number(21),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(24, "video", "Overwatch Clip").child_without_number(20),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(30, "video", "apex")
            .container()
            .child_without_number(10),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(31, "video", "Apex Clip").child_without_number(30),
    )
    .await;
    insert_media(&app.pool, Seed::new(40, "video", "anime").container()).await;
    insert_media(
        &app.pool,
        Seed::new(41, "video", "Anime Episode").child_without_number(40),
    )
    .await;

    insert_tag(&app.pool, 1, "hidden-tag").await;
    insert_tag(&app.pool, 2, "shared").await;
    insert_tag(&app.pool, 3, "visible-tag").await;
    attach_tag(&app.pool, 23, 1).await;
    attach_tag(&app.pool, 23, 2).await;
    attach_tag(&app.pool, 31, 2).await;
    attach_tag(&app.pool, 31, 3).await;

    let (status, body) = app.get("/api/library/containers").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    let containers = body["items"].as_array().expect("container items");
    let by_title = |title: &str| {
        containers
            .iter()
            .find(|item| item["title"] == title)
            .unwrap_or_else(|| panic!("container {title} should be listed"))
    };
    assert_eq!(by_title("short")["parentId"], Value::Null);
    assert_eq!(by_title("overwatch")["parentId"], 10);
    assert_eq!(by_title("kiriko")["parentId"], 20);
    assert_eq!(by_title("tracer")["parentId"], 20);
    assert_eq!(by_title("apex")["parentId"], 10);
    assert_eq!(by_title("anime")["parentId"], Value::Null);
    assert_eq!(containers.len(), 6);

    let (status, body) = app.get("/api/media?excludeContainerIds=20").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["total"], 6);
    assert_eq!(sorted_ids(&body), vec![1, 10, 30, 31, 40, 41]);

    let (status, body) = app
        .get("/api/media?excludeContainerIds=20&excludeContainerIds=20")
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(sorted_ids(&body), vec![1, 10, 30, 31, 40, 41]);

    let (status, body) = app
        .get("/api/media?excludeContainerIds=10&excludeContainerIds=40")
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(sorted_ids(&body), vec![1]);

    let (status, body) = app.get("/api/library?excludeContainerIds=10").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(sorted_ids(&body), vec![1, 40]);

    let (status, body) = app
        .get("/api/library?q=overwatch&excludeContainerIds=20")
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["total"], 0);
    assert_eq!(sorted_ids(&body), Vec::<i64>::new());

    let (status, body) = app.get("/api/media?q=Kiriko&excludeContainerIds=20").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["total"], 0);

    let (status, body) = app
        .get("/api/media?tag=shared&excludeContainerIds=20")
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(sorted_ids(&body), vec![31]);

    let (status, body) = app
        .get("/api/media?tag=hidden-tag&excludeContainerIds=20")
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["total"], 0);

    let (status, body) = app.get("/api/tags?excludeContainerIds=20").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    let tags: Vec<(&str, i64)> = body["items"]
        .as_array()
        .expect("tag items")
        .iter()
        .map(|item| {
            (
                item["name"].as_str().expect("tag name"),
                item["count"].as_i64().expect("tag count"),
            )
        })
        .collect();
    assert_eq!(tags, vec![("shared", 1), ("visible-tag", 1)]);

    let (status, body) = app.get("/api/tags").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    let tags: Vec<(&str, i64)> = body["items"]
        .as_array()
        .expect("tag items")
        .iter()
        .map(|item| {
            (
                item["name"].as_str().expect("tag name"),
                item["count"].as_i64().expect("tag count"),
            )
        })
        .collect();
    assert_eq!(
        tags,
        vec![("shared", 2), ("hidden-tag", 1), ("visible-tag", 1)]
    );

    for uri in [
        "/api/media?excludeContainerIds=abc",
        "/api/media?excludeContainerIds=0",
        "/api/library?excludeContainerIds=-1",
        "/api/tags?excludeContainerIds=abc",
        "/api/tags?excludeContainerIds=0",
    ] {
        let (status, body) = app.get(uri).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "uri {uri}");
        assert_eq!(body["error"], "bad_request", "uri {uri}");
    }
}

#[tokio::test]
async fn library_list_returns_only_entities_with_container_aggregates() {
    let app = TestApp::new().await;
    insert_media(
        &app.pool,
        Seed::new(1, "movie", "Solo Movie").created("2024-01-01 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(10, "series", "Show")
            .container()
            .created("2024-01-02 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(11, "series", "S1E1")
            .episode(1, 10)
            .season(1)
            .duration(600.0),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(12, "series", "S2E1")
            .episode(1, 10)
            .season(2)
            .duration(600.0),
    )
    .await;
    insert_watch_state(
        &app.pool,
        11,
        600.0,
        Some(600.0),
        "watched",
        false,
        "2024-02-01 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        12,
        300.0,
        Some(600.0),
        "watching",
        false,
        "2024-02-02 00:00:00",
    )
    .await;

    let (status, body) = app.get("/api/library").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 2);
    assert_eq!(sorted_ids(&body), vec![1, 10]);

    let show = body["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|item| item["id"] == 10)
        .expect("container should be listed");
    assert_eq!(show["isContainer"], true);
    assert_eq!(show["episodeCount"], 2);
    assert_eq!(show["seasonCount"], 2);
    assert_eq!(show["posterUrl"], "/api/media/10/thumbnail?v=0-0");
    assert_eq!(show["backdropUrl"], "/api/media/10/banner?v=0-0");
    assert_eq!(show["available"], true);
    assert_eq!(show["progressPct"], 75.0);
    assert_eq!(show["watchStatus"], "watching");

    let movie = body["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|item| item["id"] == 1)
        .expect("movie should be listed");
    assert_eq!(movie["episodeCount"], Value::Null);
    assert_eq!(movie["seasonCount"], Value::Null);
}

#[tokio::test]
async fn media_list_only_containers_returns_only_containers() {
    let app = TestApp::new().await;
    insert_tag(&app.pool, 1, "kiriko").await;
    insert_media(&app.pool, Seed::new(10, "video", "Kiriko").container()).await;
    insert_media(
        &app.pool,
        Seed::new(11, "video", "Clip").child_without_number(10),
    )
    .await;
    attach_tag(&app.pool, 10, 1).await;
    attach_tag(&app.pool, 11, 1).await;

    let (status, body) = app.get("/api/media?tag=kiriko").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["total"], 2);

    let (status, body) = app.get("/api/media?tag=kiriko&onlyContainers=true").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["total"], 1);
    assert_eq!(body["items"][0]["id"], 10);
}

#[tokio::test]
async fn detail_nested_container_episode_includes_its_episode_count() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(10, "video", "Anime").container()).await;
    insert_media(
        &app.pool,
        Seed::new(20, "video", "Neo")
            .container()
            .child_without_number(10),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(21, "video", "Episode 1").episode(1, 20),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(22, "video", "Episode 2").episode(2, 20),
    )
    .await;

    let (status, body) = app.get("/api/media/10").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    let nested = body["episodes"]
        .as_array()
        .expect("episodes")
        .iter()
        .find(|episode| episode["id"] == 20)
        .expect("nested container episode");
    assert_eq!(nested["isContainer"], true);
    assert_eq!(nested["episodeCount"], 2);
    assert_eq!(nested["seasonCount"], 1);
}

#[tokio::test]
async fn library_detail_orders_unnumbered_episodes_newest_first() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(10, "video", "Collection").container()).await;
    insert_media(
        &app.pool,
        Seed::new(11, "video", "Oldest")
            .child_without_number(10)
            .created("2024-01-01T00:00:00Z"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(12, "video", "Newest")
            .child_without_number(10)
            .created("2024-03-01T00:00:00Z"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(13, "video", "Middle")
            .child_without_number(10)
            .created("2024-02-01T00:00:00Z"),
    )
    .await;

    let (status, body) = app.get("/api/library/10").await;
    assert_eq!(status, StatusCode::OK, "body {body}");

    let episode_ids: Vec<i64> = body["episodes"]
        .as_array()
        .expect("episodes")
        .iter()
        .map(|episode| episode["id"].as_i64().expect("episode id"))
        .collect();
    assert_eq!(episode_ids, vec![12, 13, 11]);

    let season_episode_ids: Vec<i64> = body["seasons"][0]["episodes"]
        .as_array()
        .expect("season episodes")
        .iter()
        .map(|episode| episode["id"].as_i64().expect("episode id"))
        .collect();
    assert_eq!(season_episode_ids, vec![12, 13, 11]);
}

#[tokio::test]
async fn library_detail_groups_seasons_with_specials_last() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(10, "series", "Show").container()).await;
    insert_media(
        &app.pool,
        Seed::new(11, "series", "S2E1").episode(1, 10).season(2),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(12, "series", "OVA").episode(1, 10).season(0),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(13, "series", "S1E1").episode(1, 10).season(1),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(14, "series", "S1E2").episode(2, 10).season(1),
    )
    .await;
    sqlx::query(
        "INSERT INTO seasons (series_id, season_number, title) VALUES (10, 2, 'Segunda parte')",
    )
    .execute(&app.pool)
    .await
    .expect("season title should insert");

    for uri in ["/api/library/10", "/api/media/10"] {
        let (status, body) = app.get(uri).await;
        assert_eq!(status, StatusCode::OK, "uri {uri}");
        let seasons = body["seasons"].as_array().expect("seasons");
        let numbers: Vec<i64> = seasons
            .iter()
            .map(|season| season["seasonNumber"].as_i64().expect("season number"))
            .collect();
        assert_eq!(numbers, vec![1, 2, 0], "uri {uri}");
        assert_eq!(seasons[1]["title"], "Segunda parte");
        let season_one_ids: Vec<i64> = seasons[0]["episodes"]
            .as_array()
            .expect("season one episodes")
            .iter()
            .map(|episode| episode["id"].as_i64().expect("episode id"))
            .collect();
        assert_eq!(season_one_ids, vec![13, 14]);
        assert_eq!(body["episodeCount"], 4);
        assert_eq!(body["seasonCount"], 3);
    }

    let (status, body) = app.get("/api/library/10/seasons").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.as_array().expect("seasons array").len(), 3);

    let (status, body) = app.get("/api/library/11").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["seasons"], json!([]));
    assert_eq!(body["seasonNumber"], 2);
    assert_eq!(body["parentTitle"], "Show");
}
