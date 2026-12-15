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
            media_root: temp_base(),
            thumb_cache_dir: temp_base().join("thumbnails"),
            thumb_width: 320,
            thumb_cache_limit_bytes: 512 * 1024 * 1024,
            thumb_concurrency: 2,
            thumb_timeout: Duration::from_secs(15),
            scan_max_depth: 8,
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

    async fn delete(&self, uri: &str) -> (StatusCode, Value) {
        self.request(Method::DELETE, uri, None).await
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

struct Seed {
    id: i64,
    path: String,
    kind: String,
    title: String,
    description: Option<String>,
    nsfw: bool,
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
            nsfw: false,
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

    fn nsfw(mut self) -> Self {
        self.nsfw = true;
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
        "INSERT INTO media (id, path, kind, title, description, nsfw, year, episode_number, season_number, parent_id, is_container, available, duration_secs, size_bytes, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, COALESCE(?, datetime('now')), COALESCE(?, datetime('now')))",
    )
    .bind(seed.id)
    .bind(&seed.path)
    .bind(&seed.kind)
    .bind(&seed.title)
    .bind(&seed.description)
    .bind(flag(seed.nsfw))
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
async fn list_filters_by_kind_tag_query_and_nsfw() {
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
        Seed::new(3, "movie", "Fantasy NSFW")
            .nsfw()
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

    let (status, body) = app
        .get("/api/media?kind=movie&kind=series&tag=fantasy&q=FANTASY")
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 2);
    assert_eq!(sorted_ids(&body), vec![1, 2]);

    let (status, body) = app
        .get("/api/media?kind=movie&kind=series&tag=fantasy&q=fantasy&nsfw=include")
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 3);
    assert_eq!(sorted_ids(&body), vec![1, 2, 3]);

    let (status, body) = app
        .get("/api/media?kind=movie&tag=fantasy&q=fantasy&nsfw=only")
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 1);
    assert_eq!(sorted_ids(&body), vec![3]);

    let (status, body) = app
        .get("/api/media?tag=fantasy&tag=drama&nsfw=include")
        .await;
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
        "/api/media?kind=book",
        "/api/media?status=paused",
        "/api/media?nsfw=maybe",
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
    assert_eq!(unavailable["thumbnailUrl"], "/api/media/1/thumbnail");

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
    assert_eq!(body["kind"], "series");
    assert_eq!(body["isContainer"], true);
    assert_eq!(body["thumbnailUrl"], "/api/media/10/thumbnail");
    assert_eq!(body["posterUrl"], "/api/media/10/thumbnail");
    assert_eq!(body["backdropUrl"], "/api/media/10/banner");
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
    assert_eq!(episodes[0]["thumbnailUrl"], "/api/media/11/thumbnail");
    assert_eq!(episodes[0]["tags"], json!(["fantasy"]));
    assert!(episodes[0]["watchState"].is_null());
    assert_eq!(episodes[0]["progressPct"], 0.0);
    assert_eq!(episodes[0]["watchStatus"], "none");
    assert_eq!(episodes[0]["parentTitle"], "Show");
    assert_eq!(episodes[0]["episodeCount"], Value::Null);

    // Legacy episodes without season_number group into a single season 1.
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
    assert_eq!(body["thumbnailUrl"], "/api/media/11/thumbnail");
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

    let (status, body) = app.patch("/api/media/abc", json!({})).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"], "bad_request");

    let (status, body) = app.delete("/api/media/abc").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"], "bad_request");
}

#[tokio::test]
async fn patch_updates_fields_and_replaces_tags() {
    let app = TestApp::new().await;
    insert_media(
        &app.pool,
        Seed::new(1, "movie", "Old Title")
            .description("old description")
            .created("2024-01-01 00:00:00"),
    )
    .await;
    insert_media(&app.pool, Seed::new(2, "series", "Other").container()).await;
    insert_tag(&app.pool, 1, "old").await;
    attach_tag(&app.pool, 1, 1).await;

    let (status, body) = app
        .patch(
            "/api/media/1",
            json!({
                "title": "  New Title  ",
                "description": "new description",
                "kind": "series",
                "nsfw": true,
                "ratingUrl": "https://example.com/anime/1",
                "tags": ["New", " old ", "new", "  "]
            }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["id"], 1);
    assert_eq!(body["title"], "New Title");
    assert_eq!(body["description"], "new description");
    assert_eq!(body["kind"], "series");
    assert_eq!(body["nsfw"], true);
    assert_eq!(body["ratingUrl"], "https://example.com/anime/1");
    assert_eq!(body["tags"], json!(["New", "old"]));
    assert_eq!(body["thumbnailUrl"], "/api/media/1/thumbnail");
    assert_eq!(body["bannerUrl"], "/api/media/1/banner");

    let kind_source: String = sqlx::query_scalar("SELECT kind_source FROM media WHERE id = 1")
        .fetch_one(&app.pool)
        .await
        .expect("kind_source should exist");
    assert_eq!(kind_source, "manual");

    let new_tag_id: i64 = sqlx::query_scalar("SELECT id FROM tags WHERE name = 'New'")
        .fetch_one(&app.pool)
        .await
        .expect("new tag should exist");
    assert!(new_tag_id > 0);

    let (status, body) = app.patch("/api/media/1", json!({ "tags": ["solo"] })).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["tags"], json!(["solo"]));

    let links: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media_tags WHERE media_id = 1")
        .fetch_one(&app.pool)
        .await
        .expect("links should count");
    assert_eq!(links, 1);
    let sources: Vec<String> =
        sqlx::query_scalar("SELECT source FROM media_tags WHERE media_id = 1")
            .fetch_all(&app.pool)
            .await
            .expect("sources should load");
    assert_eq!(sources, vec!["manual".to_string()]);

    let (status, body) = app.get("/api/tags").await;
    assert_eq!(status, StatusCode::OK);
    let items = body["items"].as_array().expect("tag items");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["name"], "solo");
    assert_eq!(items[0]["count"], 1);

    let (status, body) = app
        .patch(
            "/api/media/1",
            json!({ "description": null, "ratingUrl": null }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["description"], Value::Null);
    assert_eq!(body["ratingUrl"], Value::Null);
    assert_eq!(body["title"], "New Title");

    let (status, body) = app
        .patch("/api/media/2", json!({ "title": "Other 2" }))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["title"], "Other 2");
    let kind_source: String = sqlx::query_scalar("SELECT kind_source FROM media WHERE id = 2")
        .fetch_one(&app.pool)
        .await
        .expect("kind_source should exist");
    assert_eq!(kind_source, "scan");

    let (status, body) = app
        .patch("/api/media/999", json!({ "title": "Nope" }))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "not_found");
}

#[tokio::test]
async fn patch_validates_input() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;

    for body in [
        json!({ "ratingUrl": "ftp://example.com" }),
        json!({ "ratingUrl": "" }),
        json!({ "kind": "book" }),
        json!({ "kind": null }),
        json!({ "title": "   " }),
        json!({ "title": null }),
        json!({ "tags": null }),
    ] {
        let (status, response) = app.patch("/api/media/1", body.clone()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "body {body}");
        assert_eq!(response["error"], "bad_request", "body {body}");
    }

    let (status, body) = app
        .patch(
            "/api/media/1",
            json!({ "ratingUrl": "http://example.com/ok" }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["ratingUrl"], "http://example.com/ok");
}

#[tokio::test]
async fn delete_removes_row_and_cascade_but_keeps_file() {
    let app = TestApp::new().await;
    let file = unique_path("delete").with_extension("mp4");
    std::fs::write(&file, b"video-bytes").expect("temp video should be written");

    let mut seed = Seed::new(5, "movie", "Delete Me");
    seed.path = file.to_string_lossy().to_string();
    insert_media(&app.pool, seed).await;
    insert_tag(&app.pool, 1, "temp").await;
    attach_tag(&app.pool, 5, 1).await;
    insert_watch_state(
        &app.pool,
        5,
        10.0,
        Some(100.0),
        "watching",
        false,
        "2024-01-01 00:00:00",
    )
    .await;

    let (status, body) = app.delete("/api/media/5").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({ "id": 5, "deleted": true }));
    assert!(file.exists(), "delete must not touch media files");

    let (status, body) = app.get("/api/media/5").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "not_found");

    let (status, body) = app.delete("/api/media/5").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "not_found");

    let tag_links: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media_tags WHERE media_id = 5")
        .fetch_one(&app.pool)
        .await
        .expect("tag links should count");
    assert_eq!(tag_links, 0);
    let watch_rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM watch_state WHERE media_id = 5")
        .fetch_one(&app.pool)
        .await
        .expect("watch rows should count");
    assert_eq!(watch_rows, 0);

    let _ = std::fs::remove_file(&file);
}

#[tokio::test]
async fn library_includes_shorts_and_videos() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;
    insert_media(&app.pool, Seed::new(2, "short", "Clip")).await;
    insert_media(&app.pool, Seed::new(3, "video", "Loose Video")).await;
    insert_media(&app.pool, Seed::new(10, "series", "Show").container()).await;
    insert_media(&app.pool, Seed::new(11, "series", "Ep").episode(1, 10)).await;

    // Shorts and videos show in the grid like any other kind; episodes never do.
    let (status, body) = app.get("/api/library").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 4);
    assert_eq!(sorted_ids(&body), vec![1, 2, 3, 10]);

    let (status, body) = app.get("/api/library?kind=video").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sorted_ids(&body), vec![3]);

    let (status, body) = app.get("/api/library?kind=short").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sorted_ids(&body), vec![2]);

    // Compat: the flat media list serves the same kinds.
    let (status, body) = app.get("/api/media?kind=short").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sorted_ids(&body), vec![2]);

    let (status, body) = app.get("/api/media?kind=video").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sorted_ids(&body), vec![3]);
}

#[tokio::test]
async fn library_folders_and_folder_filter() {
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

    let (status, body) = app.get("/api/library/folders?nsfw=include").await;
    assert_eq!(status, StatusCode::OK);
    let folders: Vec<(String, i64)> = body["items"]
        .as_array()
        .expect("folder items")
        .iter()
        .map(|item| {
            (
                item["folder"].as_str().expect("folder").to_string(),
                item["count"].as_i64().expect("count"),
            )
        })
        .collect();
    let mut sorted = folders.clone();
    sorted.sort();
    assert_eq!(
        sorted,
        vec![
            ("__root__".to_string(), 1),
            ("folders".to_string(), 1),
            ("folders/peliculas".to_string(), 1),
            ("folders/series".to_string(), 1),
            ("folders/shorts".to_string(), 1),
            ("folders/videos".to_string(), 1),
        ]
    );

    let (status, body) = app
        .get("/api/library?folder=folders/series&nsfw=include")
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sorted_ids(&body), vec![10]);

    let (status, body) = app.get("/api/library?folder=__root__&nsfw=include").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sorted_ids(&body), vec![5]);

    let (status, body) = app.get("/api/library?folder=folders&nsfw=include").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sorted_ids(&body), vec![4]);

    let (status, body) = app
        .get("/api/library?folder=folders/peliculas&nsfw=include")
        .await;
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
    assert_eq!(show["posterUrl"], "/api/media/10/thumbnail");
    assert_eq!(show["backdropUrl"], "/api/media/10/banner");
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

    // Kind filter still applies to entities only.
    let (status, body) = app.get("/api/library?kind=series").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sorted_ids(&body), vec![10]);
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

#[tokio::test]
async fn patch_episode_season_and_number() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(10, "series", "Show").container()).await;
    insert_media(&app.pool, Seed::new(11, "series", "Ep").episode(1, 10)).await;

    let (status, body) = app
        .patch("/api/media/11", json!({ "seasonNumber": -1 }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"], "bad_request");

    let (status, body) = app
        .patch(
            "/api/media/11",
            json!({ "seasonNumber": 3, "episodeNumber": 7 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["seasonNumber"], 3);
    assert_eq!(body["episodeNumber"], 7);

    let season_rows: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM seasons WHERE series_id = 10 AND season_number = 3",
    )
    .fetch_one(&app.pool)
    .await
    .expect("season row should exist");
    assert_eq!(season_rows, 1);
}
