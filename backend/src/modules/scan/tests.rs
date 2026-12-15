use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use tower::ServiceExt;

use crate::config::Config;
use crate::state::AppState;

use super::*;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

struct TestEnv {
    root: PathBuf,
    media_root: PathBuf,
    state: AppState,
    pool: SqlitePool,
}

impl Drop for TestEnv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

#[derive(Debug, sqlx::FromRow)]
struct MediaRow {
    id: i64,
    kind: String,
    title: String,
    year: Option<i64>,
    episode_number: Option<i64>,
    season_number: Option<i64>,
    parent_id: Option<i64>,
    is_container: i64,
    duration_secs: Option<f64>,
    available: i64,
    kind_source: String,
    size_bytes: Option<i64>,
    mtime: Option<i64>,
}

async fn setup() -> TestEnv {
    let unique = TEMP_COUNTER.fetch_add(1, Ordering::SeqCst);
    let root = std::env::temp_dir().join(format!("scan-test-{}-{unique}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let media_root = root.join("media");
    std::fs::create_dir_all(&media_root).expect("media root should be created");

    let db_path = root.join("library.db");
    let database_url = format!("sqlite://{}?mode=rwc", db_path.display());
    let options = SqliteConnectOptions::from_str(&database_url)
        .expect("database url should parse")
        .create_if_missing(true)
        .foreign_keys(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await
        .expect("database should connect");
    crate::core::db::migrate(&pool)
        .await
        .expect("migrations should run");

    let config = Config {
        bind_addr: "127.0.0.1:0".parse().expect("addr should parse"),
        database_url,
        media_root: media_root.clone(),
        thumb_cache_dir: root.join("thumbnails"),
        thumb_width: 320,
        thumb_cache_limit_bytes: 512 * 1024 * 1024,
        thumb_concurrency: 2,
        thumb_timeout: Duration::from_secs(15),
        scan_max_depth: 8,
    };
    let state = AppState::new(Arc::new(config), pool.clone());

    TestEnv {
        root,
        media_root,
        state,
        pool,
    }
}

fn write_file(base: &Path, relative: &str, bytes: &[u8]) {
    let path = base.join(relative);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("parent directory should be created");
    }
    std::fs::write(path, bytes).expect("file should be written");
}

fn seed_library(media_root: &Path) {
    write_file(media_root, "Movies/The.Matrix.1999.mkv", b"dummy movie");
    write_file(media_root, "Series/Show/Show.S01E01.mkv", b"dummy ep1");
    write_file(media_root, "Series/Show/Show.S01E02.mkv", b"dummy ep2");
    write_file(media_root, "shorts/funny.mp4", b"dummy short");
    write_file(media_root, "shorts/other.webm", b"dummy short 2");
    write_file(
        media_root,
        "anime/Some Anime/01 - Pilot.mkv",
        b"dummy anime 1",
    );
    write_file(
        media_root,
        "anime/Some Anime/02 - Next.mkv",
        b"dummy anime 2",
    );
    write_file(media_root, "Broken/bad.mp4", b"corrupt dummy");

    write_file(media_root, ".hidden/secret.mp4", b"hidden");
    write_file(media_root, "Movies/.hidden.mp4", b"hidden");
    write_file(media_root, "Movies/trailer.mp4.part", b"downloading");
    write_file(media_root, "Movies/clip.mp4.tmp", b"temporary");
    write_file(media_root, "Movies/thing.mkv.!qb", b"torrent");
    write_file(media_root, "@eaDir/preview.mp4", b"synology");
    write_file(media_root, "#recycle/old.mp4", b"recycle");
    write_file(media_root, "Movies/readme.txt", b"not a video");
}

async fn fetch_media(pool: &SqlitePool, path: &str) -> MediaRow {
    sqlx::query_as::<_, MediaRow>(
        "SELECT id, kind, title, year, episode_number, season_number, parent_id, is_container, \
         duration_secs, available, kind_source, size_bytes, mtime FROM media WHERE path = ?",
    )
    .bind(path)
    .fetch_one(pool)
    .await
    .expect("media row should exist")
}

async fn response_json(response: axum::response::Response) -> serde_json::Value {
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body should be readable");
    serde_json::from_slice(&bytes).expect("body should be JSON")
}

#[tokio::test]
async fn scan_indexes_tree_and_infers_structure() {
    let env = setup().await;
    seed_library(&env.media_root);

    let response = run_scan(&env.state, false)
        .await
        .expect("scan should succeed");

    assert_eq!(response.found, 8);
    assert_eq!(response.created, 10);
    assert_eq!(response.updated, 0);
    assert_eq!(response.missing, 0);
    assert_eq!(response.errors, 8);
    assert!(response.message.is_some());

    let matrix = fetch_media(&env.pool, "Movies/The.Matrix.1999.mkv").await;
    assert_eq!(matrix.kind, "movie");
    assert_eq!(matrix.title, "The Matrix");
    assert_eq!(matrix.year, Some(1999));
    assert_eq!(matrix.episode_number, None);
    assert_eq!(matrix.parent_id, None);
    assert_eq!(matrix.is_container, 0);
    assert_eq!(matrix.available, 1);
    assert_eq!(matrix.kind_source, "scan");
    assert_eq!(matrix.duration_secs, None);

    let series = fetch_media(&env.pool, "Series/Show").await;
    assert_eq!(series.kind, "series");
    assert_eq!(series.is_container, 1);
    assert_eq!(series.title, "Show");
    assert_eq!(series.duration_secs, None);
    assert_eq!(series.episode_number, None);
    assert_eq!(series.parent_id, None);

    let episode_one = fetch_media(&env.pool, "Series/Show/Show.S01E01.mkv").await;
    let episode_two = fetch_media(&env.pool, "Series/Show/Show.S01E02.mkv").await;
    assert_eq!(episode_one.parent_id, Some(series.id));
    assert_eq!(episode_two.parent_id, Some(series.id));
    assert_eq!(episode_one.episode_number, Some(1));
    assert_eq!(episode_two.episode_number, Some(2));
    assert_eq!(episode_one.kind, "series");
    assert_eq!(episode_one.is_container, 0);

    let anime = fetch_media(&env.pool, "anime/Some Anime").await;
    assert_eq!(anime.kind, "series");
    assert_eq!(anime.is_container, 1);
    assert_eq!(anime.title, "Some Anime");

    let anime_episode_one = fetch_media(&env.pool, "anime/Some Anime/01 - Pilot.mkv").await;
    let anime_episode_two = fetch_media(&env.pool, "anime/Some Anime/02 - Next.mkv").await;
    assert_eq!(anime_episode_one.kind, "series");
    assert_eq!(anime_episode_two.kind, "series");
    assert_eq!(anime_episode_one.parent_id, Some(anime.id));
    assert_eq!(anime_episode_two.parent_id, Some(anime.id));
    assert_eq!(anime_episode_one.episode_number, Some(1));
    assert_eq!(anime_episode_two.episode_number, Some(2));

    let short_one = fetch_media(&env.pool, "shorts/funny.mp4").await;
    let short_two = fetch_media(&env.pool, "shorts/other.webm").await;
    assert_eq!(short_one.kind, "short");
    assert_eq!(short_two.kind, "short");
    assert_eq!(short_one.parent_id, None);
    assert_eq!(short_two.parent_id, None);
    assert_eq!(short_one.is_container, 0);
    assert_eq!(short_two.is_container, 0);

    let shorts_container: Option<i64> =
        sqlx::query_scalar("SELECT id FROM media WHERE path = 'shorts'")
            .fetch_optional(&env.pool)
            .await
            .expect("query should work");
    assert_eq!(shorts_container, None);

    let broken = fetch_media(&env.pool, "Broken/bad.mp4").await;
    assert_eq!(broken.kind, "movie");
    assert_eq!(broken.available, 1);
    assert_eq!(broken.duration_secs, None);
}

#[tokio::test]
async fn second_scan_does_not_duplicate_rows() {
    let env = setup().await;
    seed_library(&env.media_root);

    let first = run_scan(&env.state, false)
        .await
        .expect("first scan should succeed");
    let count_after_first: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media")
        .fetch_one(&env.pool)
        .await
        .expect("count should work");
    assert_eq!(count_after_first, 10);

    let second = run_scan(&env.state, false)
        .await
        .expect("second scan should succeed");

    assert_eq!(second.run_id, first.run_id + 1);
    assert_eq!(second.found, 8);
    assert_eq!(second.created, 0);
    assert_eq!(second.updated, 10);
    assert_eq!(second.missing, 0);

    let count_after_second: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media")
        .fetch_one(&env.pool)
        .await
        .expect("count should work");
    assert_eq!(count_after_second, count_after_first);

    let distinct_paths: i64 = sqlx::query_scalar("SELECT COUNT(DISTINCT path) FROM media")
        .fetch_one(&env.pool)
        .await
        .expect("count should work");
    assert_eq!(distinct_paths, count_after_first);
}

#[tokio::test]
async fn manual_edits_are_preserved_on_rescan() {
    let env = setup().await;
    seed_library(&env.media_root);
    run_scan(&env.state, false)
        .await
        .expect("initial scan should succeed");

    let matrix_id: i64 =
        sqlx::query_scalar("SELECT id FROM media WHERE path = 'Movies/The.Matrix.1999.mkv'")
            .fetch_one(&env.pool)
            .await
            .expect("movie id should exist");
    sqlx::query(
        "UPDATE media SET title = 'Custom Matrix', kind = 'series', kind_source = 'manual', \
         description = 'keep me', nsfw = 1 WHERE id = ?",
    )
    .bind(matrix_id)
    .execute(&env.pool)
    .await
    .expect("manual update should work");

    let new_bytes = b"a much longer dummy payload for the manual edit test";
    std::fs::write(env.media_root.join("Movies/The.Matrix.1999.mkv"), new_bytes)
        .expect("file should be rewritten");

    let response = run_scan(&env.state, false)
        .await
        .expect("rescan should succeed");
    assert_eq!(response.created, 0);
    assert_eq!(response.missing, 0);

    let row = fetch_media(&env.pool, "Movies/The.Matrix.1999.mkv").await;
    assert_eq!(row.id, matrix_id);
    assert_eq!(row.title, "Custom Matrix");
    assert_eq!(row.kind, "series");
    assert_eq!(row.kind_source, "manual");
    assert_eq!(row.available, 1);
    assert_eq!(row.size_bytes, Some(new_bytes.len() as i64));
    assert!(row.mtime.is_some());
    assert_eq!(row.year, Some(1999));

    let (description, nsfw): (Option<String>, i64) =
        sqlx::query_as("SELECT description, nsfw FROM media WHERE id = ?")
            .bind(matrix_id)
            .fetch_one(&env.pool)
            .await
            .expect("metadata should be readable");
    assert_eq!(description.as_deref(), Some("keep me"));
    assert_eq!(nsfw, 1);
}

#[tokio::test]
async fn manual_container_edits_are_preserved_on_rescan() {
    let env = setup().await;
    seed_library(&env.media_root);
    run_scan(&env.state, false)
        .await
        .expect("initial scan should succeed");

    let series_id: i64 = sqlx::query_scalar("SELECT id FROM media WHERE path = 'Series/Show'")
        .fetch_one(&env.pool)
        .await
        .expect("series id should exist");
    sqlx::query(
        "UPDATE media SET title = 'Mi Serie', kind = 'series', kind_source = 'manual' WHERE id = ?",
    )
    .bind(series_id)
    .execute(&env.pool)
    .await
    .expect("manual update should work");

    run_scan(&env.state, false)
        .await
        .expect("rescan should succeed");

    let row = fetch_media(&env.pool, "Series/Show").await;
    assert_eq!(row.title, "Mi Serie");
    assert_eq!(row.kind, "series");
    assert_eq!(row.kind_source, "manual");
    assert_eq!(row.is_container, 1);
    assert_eq!(row.available, 1);
}

#[tokio::test]
async fn renamed_file_marks_old_row_unavailable() {
    let env = setup().await;
    seed_library(&env.media_root);
    run_scan(&env.state, false)
        .await
        .expect("initial scan should succeed");

    std::fs::rename(
        env.media_root.join("Movies/The.Matrix.1999.mkv"),
        env.media_root.join("Movies/The.Matrix.Reloaded.mkv"),
    )
    .expect("rename should work");

    let response = run_scan(&env.state, false)
        .await
        .expect("rescan should succeed");
    assert_eq!(response.found, 8);
    assert_eq!(response.created, 1);
    assert_eq!(response.missing, 1);

    let old = fetch_media(&env.pool, "Movies/The.Matrix.1999.mkv").await;
    assert_eq!(old.available, 0);

    let new = fetch_media(&env.pool, "Movies/The.Matrix.Reloaded.mkv").await;
    assert_eq!(new.available, 1);
    assert_eq!(new.title, "The Matrix Reloaded");
    assert_eq!(new.kind, "movie");
}

#[tokio::test]
async fn series_survives_dropping_to_one_episode() {
    let env = setup().await;
    write_file(&env.media_root, "Series/Show/Show.S01E01.mkv", b"dummy ep1");
    write_file(&env.media_root, "Series/Show/Show.S01E02.mkv", b"dummy ep2");

    run_scan(&env.state, false)
        .await
        .expect("initial scan should succeed");
    let container = fetch_media(&env.pool, "Series/Show").await;
    assert_eq!(container.is_container, 1);

    std::fs::remove_file(env.media_root.join("Series/Show/Show.S01E02.mkv"))
        .expect("episode removal should work");

    run_scan(&env.state, false)
        .await
        .expect("rescan should succeed");

    let container = fetch_media(&env.pool, "Series/Show").await;
    assert_eq!(container.is_container, 1);
    assert_eq!(container.available, 1);

    let episode = fetch_media(&env.pool, "Series/Show/Show.S01E01.mkv").await;
    assert_eq!(episode.kind, "series");
    assert_eq!(episode.parent_id, Some(container.id));
    assert_eq!(episode.available, 1);
}

fn media_tools_available() -> bool {
    ["ffmpeg", "ffprobe"].iter().all(|tool| {
        std::process::Command::new(tool)
            .arg("-version")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok()
    })
}

fn write_real_video(base: &Path, relative: &str) {
    let path = base.join(relative);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("parent directory should be created");
    }
    let status = std::process::Command::new("ffmpeg")
        .args([
            "-y",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            "testsrc=size=160x120:rate=10",
        ])
        .args(["-t", "1", "-pix_fmt", "yuv420p"])
        .arg(&path)
        .status()
        .expect("ffmpeg should run");
    assert!(status.success(), "ffmpeg failed to generate test video");
}

#[tokio::test]
async fn short_duration_only_wins_without_series_structure() {
    if !media_tools_available() {
        return;
    }
    let env = setup().await;
    // 1-second clips: a loose clip is a short, but files carrying an SxxExx
    // marker (or living under a season/series folder) are episodes even when
    // brief — an episode must never become a library card of its own.
    write_real_video(&env.media_root, "clips/suelto.mp4");
    write_real_video(&env.media_root, "SerieCorta/Show.S01E01.mp4");
    write_real_video(&env.media_root, "SerieCorta/Show.S01E02.mp4");

    let response = run_scan(&env.state, false)
        .await
        .expect("scan should succeed");
    assert_eq!(response.found, 3);
    assert_eq!(response.errors, 0);

    let short = fetch_media(&env.pool, "clips/suelto.mp4").await;
    assert_eq!(short.kind, "short");
    assert_eq!(short.parent_id, None);

    let container = fetch_media(&env.pool, "SerieCorta").await;
    assert_eq!(container.is_container, 1);
    assert_eq!(container.kind, "series");

    let episode = fetch_media(&env.pool, "SerieCorta/Show.S01E01.mp4").await;
    assert_eq!(episode.kind, "series");
    assert_eq!(episode.parent_id, Some(container.id));
    assert_eq!(episode.season_number, Some(1));
}

#[tokio::test]
async fn scan_assigns_path_tags_and_preserves_existing_tags() {
    let env = setup().await;
    write_file(
        &env.media_root,
        "folders/genshin_impact/furina/clip.mp4",
        b"dummy clip",
    );
    write_file(
        &env.media_root,
        "folders/overwatch/kiriko/asrm/audio.mp4",
        b"dummy audio",
    );

    run_scan(&env.state, false)
        .await
        .expect("scan should succeed");

    let clip = fetch_media(&env.pool, "folders/genshin_impact/furina/clip.mp4").await;
    let clip_tags: Vec<String> = sqlx::query_scalar(
        "SELECT t.name FROM tags t JOIN media_tags mt ON mt.tag_id = t.id \
         WHERE mt.media_id = ? ORDER BY t.name",
    )
    .bind(clip.id)
    .fetch_all(&env.pool)
    .await
    .expect("clip tags should load");
    assert_eq!(
        clip_tags,
        vec!["furina".to_string(), "genshinImpact".to_string()]
    );

    let audio = fetch_media(&env.pool, "folders/overwatch/kiriko/asrm/audio.mp4").await;
    let audio_tags: Vec<String> = sqlx::query_scalar(
        "SELECT t.name FROM tags t JOIN media_tags mt ON mt.tag_id = t.id \
         WHERE mt.media_id = ? ORDER BY t.name",
    )
    .bind(audio.id)
    .fetch_all(&env.pool)
    .await
    .expect("audio tags should load");
    assert_eq!(
        audio_tags,
        vec![
            "asrm".to_string(),
            "kiriko".to_string(),
            "overwatch".to_string()
        ]
    );

    sqlx::query("INSERT INTO tags (name) VALUES ('favorito')")
        .execute(&env.pool)
        .await
        .expect("manual tag should be created");
    let manual_id: i64 = sqlx::query_scalar("SELECT id FROM tags WHERE name = 'favorito'")
        .fetch_one(&env.pool)
        .await
        .expect("manual tag should exist");
    sqlx::query("DELETE FROM media_tags WHERE media_id = ?")
        .bind(clip.id)
        .execute(&env.pool)
        .await
        .expect("auto tags should be cleared");
    sqlx::query("INSERT INTO media_tags (media_id, tag_id, source) VALUES (?, ?, 'manual')")
        .bind(clip.id)
        .bind(manual_id)
        .execute(&env.pool)
        .await
        .expect("manual link should be created");
    sqlx::query("INSERT INTO tags (name) VALUES ('viejo')")
        .execute(&env.pool)
        .await
        .expect("stale tag should be created");
    let stale_id: i64 = sqlx::query_scalar("SELECT id FROM tags WHERE name = 'viejo'")
        .fetch_one(&env.pool)
        .await
        .expect("stale tag should exist");
    sqlx::query("INSERT INTO media_tags (media_id, tag_id, source) VALUES (?, ?, 'auto')")
        .bind(clip.id)
        .bind(stale_id)
        .execute(&env.pool)
        .await
        .expect("stale auto link should be created");

    run_scan(&env.state, false)
        .await
        .expect("rescan should succeed");

    let after: Vec<String> = sqlx::query_scalar(
        "SELECT t.name FROM tags t JOIN media_tags mt ON mt.tag_id = t.id \
         WHERE mt.media_id = ? ORDER BY t.name",
    )
    .bind(clip.id)
    .fetch_all(&env.pool)
    .await
    .expect("tags after rescan should load");
    assert_eq!(
        after,
        vec![
            "favorito".to_string(),
            "furina".to_string(),
            "genshinImpact".to_string()
        ]
    );
}

#[tokio::test]
async fn shorts_do_not_create_container() {
    let env = setup().await;
    write_file(&env.media_root, "shorts/a.mp4", b"dummy a");
    write_file(&env.media_root, "shorts/b.mp4", b"dummy b");

    let response = run_scan(&env.state, false)
        .await
        .expect("scan should succeed");

    assert_eq!(response.found, 2);
    assert_eq!(response.created, 2);

    let containers: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media WHERE is_container = 1")
        .fetch_one(&env.pool)
        .await
        .expect("count should work");
    assert_eq!(containers, 0);

    let parented: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM media WHERE parent_id IS NOT NULL")
            .fetch_one(&env.pool)
            .await
            .expect("count should work");
    assert_eq!(parented, 0);

    let kinds: Vec<String> = sqlx::query_scalar("SELECT kind FROM media ORDER BY path")
        .fetch_all(&env.pool)
        .await
        .expect("query should work");
    assert_eq!(kinds, vec!["short".to_string(), "short".to_string()]);
}

#[tokio::test]
async fn scan_groups_season_folders_under_one_series() {
    let env = setup().await;
    write_file(
        &env.media_root,
        "Series/Show/Season 1/Show.S01E01.mkv",
        b"dummy s1",
    );
    write_file(
        &env.media_root,
        "Series/Show/Season 2/Show.S02E01.mkv",
        b"dummy s2",
    );
    write_file(
        &env.media_root,
        "Series/Show/Specials/Show.OVA.mkv",
        b"dummy special",
    );

    run_scan(&env.state, false)
        .await
        .expect("scan should succeed");

    let containers: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media WHERE is_container = 1")
        .fetch_one(&env.pool)
        .await
        .expect("count should work");
    assert_eq!(containers, 1);

    let series = fetch_media(&env.pool, "Series/Show").await;
    let s1 = fetch_media(&env.pool, "Series/Show/Season 1/Show.S01E01.mkv").await;
    let s2 = fetch_media(&env.pool, "Series/Show/Season 2/Show.S02E01.mkv").await;
    let special = fetch_media(&env.pool, "Series/Show/Specials/Show.OVA.mkv").await;
    assert_eq!(s1.parent_id, Some(series.id));
    assert_eq!(s2.parent_id, Some(series.id));
    assert_eq!(special.parent_id, Some(series.id));
    assert_eq!(s1.season_number, Some(1));
    assert_eq!(s2.season_number, Some(2));
    assert_eq!(special.season_number, Some(0));
    assert_eq!(s1.episode_number, Some(1));

    let seasons: Vec<i64> = sqlx::query_scalar(
        "SELECT season_number FROM seasons WHERE series_id = ? ORDER BY season_number",
    )
    .bind(series.id)
    .fetch_all(&env.pool)
    .await
    .expect("seasons should load");
    assert_eq!(seasons, vec![0, 1, 2]);
}

#[tokio::test]
async fn scan_single_episode_series_becomes_container() {
    let env = setup().await;
    write_file(
        &env.media_root,
        "Series/Lonely/Lonely.S01E01.mkv",
        b"dummy ep",
    );

    run_scan(&env.state, false)
        .await
        .expect("scan should succeed");

    let container = fetch_media(&env.pool, "Series/Lonely").await;
    assert_eq!(container.is_container, 1);
    assert_eq!(container.kind, "series");

    let episode = fetch_media(&env.pool, "Series/Lonely/Lonely.S01E01.mkv").await;
    assert_eq!(episode.parent_id, Some(container.id));
    assert_eq!(episode.season_number, Some(1));
    assert_eq!(episode.episode_number, Some(1));
}

#[tokio::test]
async fn scan_indexes_folders_layout() {
    let env = setup().await;
    // folders/series/<show>/season folders + specials
    write_file(
        &env.media_root,
        "folders/series/Show/Season 1/Show.S01E01.mkv",
        b"dummy s1e1",
    );
    write_file(
        &env.media_root,
        "folders/series/Show/Season 2/Show.S02E01.mkv",
        b"dummy s2e1",
    );
    write_file(
        &env.media_root,
        "folders/series/Show/Specials/Show.OVA.mkv",
        b"dummy ova",
    );
    // folders/anime/<show>/…
    write_file(
        &env.media_root,
        "folders/anime/Frieren/01 - Genie.mkv",
        b"dummy a1",
    );
    write_file(
        &env.media_root,
        "folders/anime/Frieren/02 - Journey.mkv",
        b"dummy a2",
    );
    // folders/peliculas/<movie>/… (largest file is the movie, extras are videos)
    write_file(
        &env.media_root,
        "folders/peliculas/Dune.2021/Dune.2021.2160p.mkv",
        b"a much larger dummy movie payload for the main feature",
    );
    write_file(
        &env.media_root,
        "folders/peliculas/Dune.2021/trailer.mkv",
        b"tiny",
    );
    write_file(
        &env.media_root,
        "folders/peliculas/Loose.Movie.2020.mkv",
        b"dummy loose",
    );
    // folders/shorts/… and folders/videos/… loose files
    write_file(&env.media_root, "folders/shorts/clip.mp4", b"dummy short");
    write_file(
        &env.media_root,
        "folders/videos/misc/longclip.mp4",
        b"dummy video",
    );
    write_file(
        &env.media_root,
        "folders/loose.mp4",
        b"dummy loose under folders",
    );

    let response = run_scan(&env.state, false)
        .await
        .expect("scan should succeed");
    assert_eq!(response.found, 11);
    assert_eq!(response.created, 13);

    let series = fetch_media(&env.pool, "folders/series/Show").await;
    assert_eq!(series.kind, "series");
    assert_eq!(series.is_container, 1);
    assert_eq!(series.title, "Show");

    let s1 = fetch_media(&env.pool, "folders/series/Show/Season 1/Show.S01E01.mkv").await;
    let s2 = fetch_media(&env.pool, "folders/series/Show/Season 2/Show.S02E01.mkv").await;
    let ova = fetch_media(&env.pool, "folders/series/Show/Specials/Show.OVA.mkv").await;
    assert_eq!(s1.parent_id, Some(series.id));
    assert_eq!(s1.season_number, Some(1));
    assert_eq!(s2.season_number, Some(2));
    assert_eq!(ova.season_number, Some(0));

    let anime = fetch_media(&env.pool, "folders/anime/Frieren").await;
    assert_eq!(anime.kind, "series");
    let a1 = fetch_media(&env.pool, "folders/anime/Frieren/01 - Genie.mkv").await;
    assert_eq!(a1.parent_id, Some(anime.id));
    assert_eq!(a1.kind, "series");
    assert_eq!(a1.season_number, Some(1));
    assert_eq!(a1.episode_number, Some(1));
    assert_eq!(a1.title, "Genie");

    let movie = fetch_media(&env.pool, "folders/peliculas/Dune.2021/Dune.2021.2160p.mkv").await;
    assert_eq!(movie.kind, "movie");
    assert_eq!(movie.title, "Dune");
    assert_eq!(movie.year, Some(2021));
    assert_eq!(movie.parent_id, None);

    let trailer = fetch_media(&env.pool, "folders/peliculas/Dune.2021/trailer.mkv").await;
    assert_eq!(trailer.kind, "video");
    assert_eq!(trailer.parent_id, None);

    let loose_movie = fetch_media(&env.pool, "folders/peliculas/Loose.Movie.2020.mkv").await;
    assert_eq!(loose_movie.kind, "movie");
    assert_eq!(loose_movie.title, "Loose Movie");
    assert_eq!(loose_movie.year, Some(2020));

    let short = fetch_media(&env.pool, "folders/shorts/clip.mp4").await;
    assert_eq!(short.kind, "short");
    assert_eq!(short.parent_id, None);

    let video = fetch_media(&env.pool, "folders/videos/misc/longclip.mp4").await;
    assert_eq!(video.kind, "video");
    assert_eq!(video.parent_id, None);

    let loose = fetch_media(&env.pool, "folders/loose.mp4").await;
    assert_eq!(loose.kind, "video");
}

#[tokio::test]
async fn scan_parents_shorts_and_videos_to_their_folder() {
    let env = setup().await;
    write_file(
        &env.media_root,
        "folders/shorts/furina/clip1.mp4",
        b"dummy s1",
    );
    write_file(
        &env.media_root,
        "folders/shorts/furina/clip2.mp4",
        b"dummy s2",
    );
    write_file(
        &env.media_root,
        "folders/shorts/loose.mp4",
        b"dummy loose short",
    );
    write_file(
        &env.media_root,
        "folders/videos/misc/long1.mp4",
        b"dummy v1",
    );
    write_file(
        &env.media_root,
        "folders/videos/misc/long2.mp4",
        b"dummy v2",
    );
    write_file(
        &env.media_root,
        "folders/videos/solo/only.mp4",
        b"dummy solo",
    );
    write_file(&env.media_root, "folders/videos/plain.mp4", b"dummy plain");

    let response = run_scan(&env.state, false)
        .await
        .expect("scan should succeed");
    assert_eq!(response.found, 7);
    assert_eq!(response.created, 9);

    let shorts_folder = fetch_media(&env.pool, "folders/shorts/furina").await;
    assert_eq!(shorts_folder.kind, "short");
    assert_eq!(shorts_folder.is_container, 1);
    assert_eq!(shorts_folder.title, "furina");

    let clip = fetch_media(&env.pool, "folders/shorts/furina/clip1.mp4").await;
    assert_eq!(clip.kind, "short");
    assert_eq!(clip.parent_id, Some(shorts_folder.id));
    assert_eq!(clip.season_number, None);
    assert_eq!(clip.episode_number, None);

    let loose_short = fetch_media(&env.pool, "folders/shorts/loose.mp4").await;
    assert_eq!(loose_short.kind, "short");
    assert_eq!(loose_short.parent_id, None);

    let videos_folder = fetch_media(&env.pool, "folders/videos/misc").await;
    assert_eq!(videos_folder.kind, "video");
    assert_eq!(videos_folder.is_container, 1);
    assert_eq!(videos_folder.title, "misc");

    let long = fetch_media(&env.pool, "folders/videos/misc/long1.mp4").await;
    assert_eq!(long.kind, "video");
    assert_eq!(long.parent_id, Some(videos_folder.id));

    // A lone file inside its own folder stays a standalone card.
    let solo = fetch_media(&env.pool, "folders/videos/solo/only.mp4").await;
    assert_eq!(solo.kind, "video");
    assert_eq!(solo.parent_id, None);

    let plain = fetch_media(&env.pool, "folders/videos/plain.mp4").await;
    assert_eq!(plain.kind, "video");
    assert_eq!(plain.parent_id, None);
}

#[tokio::test]
async fn scan_pools_mixed_shorts_and_videos_under_one_folder() {
    let env = setup().await;
    // Same collection ("kiriko") spread over misc nesting and both categories.
    write_file(
        &env.media_root,
        "folders/overwatch/kiriko/asrm/short1.mp4",
        b"dummy k1",
    );
    write_file(
        &env.media_root,
        "folders/overwatch/kiriko/asrm/short2.mp4",
        b"dummy k2",
    );
    write_file(
        &env.media_root,
        "folders/overwatch/kiriko/long1.mkv",
        b"dummy k3",
    );
    write_file(
        &env.media_root,
        "folders/shorts/kiriko/clip.mp4",
        b"dummy k4",
    );
    write_file(
        &env.media_root,
        "folders/videos/kiriko/long2.mkv",
        b"dummy k5",
    );
    write_file(
        &env.media_root,
        "folders/overwatch/other.mp4",
        b"dummy other",
    );

    let response = run_scan(&env.state, false)
        .await
        .expect("scan should succeed");
    assert_eq!(response.found, 6);

    // Exactly one kiriko container englobes all five files.
    let containers: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM media WHERE is_container = 1 AND (path LIKE '%kiriko%' OR title = 'kiriko')",
    )
    .fetch_one(&env.pool)
    .await
    .expect("container count should work");
    assert_eq!(containers, 1);

    let folder = fetch_media(&env.pool, "folders/overwatch/kiriko").await;
    assert_eq!(folder.is_container, 1);
    assert_eq!(folder.kind, "video");
    assert_eq!(folder.title, "kiriko");

    for path in [
        "folders/overwatch/kiriko/asrm/short1.mp4",
        "folders/overwatch/kiriko/asrm/short2.mp4",
        "folders/overwatch/kiriko/long1.mkv",
        "folders/shorts/kiriko/clip.mp4",
        "folders/videos/kiriko/long2.mkv",
    ] {
        let file = fetch_media(&env.pool, path).await;
        assert_eq!(file.parent_id, Some(folder.id), "path {path}");
    }

    let clip = fetch_media(&env.pool, "folders/shorts/kiriko/clip.mp4").await;
    assert_eq!(clip.kind, "short");

    let other = fetch_media(&env.pool, "folders/overwatch/other.mp4").await;
    assert_eq!(other.parent_id, None);
}

#[tokio::test]
async fn scan_indexes_direct_folder_structure() {
    let env = setup().await;
    write_file(&env.media_root, "folders/overwatch/kiriko/clip.mp4", b"k1");
    write_file(
        &env.media_root,
        "folders/overwatch/kiriko/asmr/clip2.mp4",
        b"k2",
    );
    write_file(
        &env.media_root,
        "folders/genshin_impact/furina/only.mp4",
        b"f1",
    );
    write_file(
        &env.media_root,
        "folders/residentEvil0/pelicula.mp4",
        b"movie",
    );
    write_file(
        &env.media_root,
        "folders/neo_genesis_evangelio/seasson_1/cap_1.mp4",
        b"e1",
    );
    write_file(
        &env.media_root,
        "folders/neo_genesis_evangelio/seasson_1/cap_2.mp4",
        b"e2",
    );
    write_file(
        &env.media_root,
        "folders/neo_genesis_evangelio/seasson_1/cap3.mp4",
        b"e3",
    );
    write_file(
        &env.media_root,
        "folders/otra_serie/seasson_2/cap1.mp4",
        b"o1",
    );

    run_scan(&env.state, false)
        .await
        .expect("scan should succeed");

    let kiriko = fetch_media(&env.pool, "folders/overwatch/kiriko").await;
    assert_eq!(kiriko.is_container, 1);
    assert_eq!(kiriko.kind, "video");
    assert_eq!(kiriko.title, "kiriko");
    for path in [
        "folders/overwatch/kiriko/clip.mp4",
        "folders/overwatch/kiriko/asmr/clip2.mp4",
    ] {
        let file = fetch_media(&env.pool, path).await;
        assert_eq!(file.parent_id, Some(kiriko.id), "path {path}");
        assert_eq!(file.kind, "video", "path {path}");
    }

    let furina = fetch_media(&env.pool, "folders/genshin_impact/furina").await;
    assert_eq!(furina.is_container, 1);
    let furina_clip = fetch_media(&env.pool, "folders/genshin_impact/furina/only.mp4").await;
    assert_eq!(furina_clip.parent_id, Some(furina.id));

    let movie = fetch_media(&env.pool, "folders/residentEvil0/pelicula.mp4").await;
    assert_eq!(movie.kind, "movie");
    assert_eq!(movie.is_container, 0);
    assert_eq!(movie.parent_id, None);
    assert_eq!(movie.title, "residentEvil0");

    let series = fetch_media(&env.pool, "folders/neo_genesis_evangelio").await;
    assert_eq!(series.is_container, 1);
    assert_eq!(series.kind, "series");
    assert_eq!(series.title, "neo genesis evangelio");

    let episode_1 = fetch_media(
        &env.pool,
        "folders/neo_genesis_evangelio/seasson_1/cap_1.mp4",
    )
    .await;
    let episode_2 = fetch_media(
        &env.pool,
        "folders/neo_genesis_evangelio/seasson_1/cap_2.mp4",
    )
    .await;
    let episode_3 = fetch_media(
        &env.pool,
        "folders/neo_genesis_evangelio/seasson_1/cap3.mp4",
    )
    .await;
    assert_eq!(episode_1.kind, "series");
    assert_eq!(episode_1.parent_id, Some(series.id));
    assert_eq!(episode_1.season_number, Some(1));
    assert_eq!(episode_1.episode_number, Some(1));
    assert_eq!(episode_2.parent_id, Some(series.id));
    assert_eq!(episode_2.episode_number, Some(2));
    assert_eq!(episode_3.parent_id, Some(series.id));
    assert_eq!(episode_3.episode_number, Some(3));

    let short_series = fetch_media(&env.pool, "folders/otra_serie").await;
    assert_eq!(short_series.is_container, 1);
    assert_eq!(short_series.kind, "series");
    let short_episode = fetch_media(&env.pool, "folders/otra_serie/seasson_2/cap1.mp4").await;
    assert_eq!(short_episode.parent_id, Some(short_series.id));
    assert_eq!(short_episode.season_number, Some(2));
    assert_eq!(short_episode.episode_number, Some(1));
}

#[tokio::test]
async fn scan_one_level_folder_rule_uses_file_count() {
    let env = setup().await;
    write_file(
        &env.media_root,
        "folders/Mi.Pelicula.2021/feature.mp4",
        b"movie",
    );
    write_file(&env.media_root, "folders/creador/clip1.mp4", b"clip one");
    write_file(&env.media_root, "folders/creador/clip2.mp4", b"clip two");

    run_scan(&env.state, false)
        .await
        .expect("scan should succeed");

    let movie = fetch_media(&env.pool, "folders/Mi.Pelicula.2021/feature.mp4").await;
    assert_eq!(movie.kind, "movie");
    assert_eq!(movie.title, "Mi Pelicula");
    assert_eq!(movie.year, Some(2021));
    assert_eq!(movie.parent_id, None);
    assert_eq!(movie.is_container, 0);

    let container = fetch_media(&env.pool, "folders/creador").await;
    assert_eq!(container.is_container, 1);
    assert_eq!(container.kind, "video");
    assert_eq!(container.title, "creador");
    for path in ["folders/creador/clip1.mp4", "folders/creador/clip2.mp4"] {
        let clip = fetch_media(&env.pool, path).await;
        assert_eq!(clip.parent_id, Some(container.id));
        assert_eq!(clip.kind, "video");
        assert_eq!(clip.is_container, 0);
    }
}

#[tokio::test]
async fn scan_one_level_folder_short_videos_stay_shorts() {
    if !media_tools_available() {
        return;
    }
    let env = setup().await;
    write_real_video(&env.media_root, "folders/un_solo/clip.mp4");
    write_real_video(&env.media_root, "folders/varios/clip1.mp4");
    write_real_video(&env.media_root, "folders/varios/clip2.mp4");

    let response = run_scan(&env.state, false)
        .await
        .expect("scan should succeed");
    assert_eq!(response.errors, 0);

    let solo = fetch_media(&env.pool, "folders/un_solo/clip.mp4").await;
    assert_eq!(solo.kind, "short");
    assert_eq!(solo.parent_id, None);

    let container = fetch_media(&env.pool, "folders/varios").await;
    assert_eq!(container.is_container, 1);
    assert_eq!(container.kind, "short");
    for path in ["folders/varios/clip1.mp4", "folders/varios/clip2.mp4"] {
        let clip = fetch_media(&env.pool, path).await;
        assert_eq!(clip.parent_id, Some(container.id));
        assert_eq!(clip.kind, "short");
    }
}

#[tokio::test]
async fn scan_resolution_suffix_does_not_create_series() {
    let env = setup().await;
    write_file(
        &env.media_root,
        "folders/x/[savetwt.com] couchpanda - 2057033736072339690 - 854x480.mp4",
        b"clip one",
    );
    write_file(&env.media_root, "folders/x/otro.mp4", b"clip two");

    run_scan(&env.state, false)
        .await
        .expect("scan should succeed");

    let container = fetch_media(&env.pool, "folders/x").await;
    assert_eq!(container.is_container, 1);
    assert_eq!(container.kind, "video");
    assert_eq!(container.title, "x");

    let clip = fetch_media(
        &env.pool,
        "folders/x/[savetwt.com] couchpanda - 2057033736072339690 - 854x480.mp4",
    )
    .await;
    assert_eq!(clip.kind, "video");
    assert_eq!(clip.parent_id, Some(container.id));
    assert_eq!(clip.season_number, None);
    assert_eq!(clip.episode_number, None);
}

#[tokio::test]
async fn http_endpoints_report_scan_and_conflict() {
    let env = setup().await;
    seed_library(&env.media_root);
    let app = router().with_state(env.state.clone());

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/")
                .body(Body::empty())
                .expect("request should build"),
        )
        .await
        .expect("request should run");
    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    let run_id = body["runId"].as_i64().expect("runId should be present");
    assert!(run_id >= 1);
    assert_eq!(body["found"], 8);
    assert_eq!(body["created"], 10);
    assert_eq!(body["updated"], 0);
    assert_eq!(body["missing"], 0);
    assert_eq!(body["errors"], 8);
    assert!(body["durationMs"].is_u64());
    assert!(body["message"].is_string());

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/status")
                .body(Body::empty())
                .expect("request should build"),
        )
        .await
        .expect("request should run");
    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    assert_eq!(body["running"], false);
    assert_eq!(body["lastRun"]["id"], run_id);
    assert_eq!(body["lastRun"]["found"], 8);
    assert_eq!(body["lastRun"]["created"], 10);
    assert_eq!(body["lastRun"]["errors"], 8);
    assert!(body["lastRun"]["startedAt"].is_string());
    assert!(body["lastRun"]["endedAt"].is_string());

    let guard = ScanGuard::acquire(&SCAN_RUNNING).expect("test should acquire scan flag");
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/")
                .body(Body::empty())
                .expect("request should build"),
        )
        .await
        .expect("request should run");
    assert_eq!(response.status(), StatusCode::CONFLICT);
    let body = response_json(response).await;
    assert_eq!(body["error"], "conflict");
    drop(guard);

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/")
                .header("content-type", "application/json")
                .body(Body::from("{\"full\":true}"))
                .expect("request should build"),
        )
        .await
        .expect("request should run");
    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    assert_eq!(body["runId"], run_id + 1);

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/")
                .header("content-type", "application/json")
                .body(Body::from("{bad"))
                .expect("request should build"),
        )
        .await
        .expect("request should run");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let guard = ScanGuard::acquire(&SCAN_RUNNING).expect("test should acquire scan flag");
    let active_id = sqlx::query(
        "INSERT INTO scan_runs (started_at) VALUES (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))",
    )
    .execute(&env.pool)
    .await
    .expect("active run should insert")
    .last_insert_rowid();
    let response = app
        .oneshot(
            Request::builder()
                .uri("/status")
                .body(Body::empty())
                .expect("request should build"),
        )
        .await
        .expect("request should run");
    let body = response_json(response).await;
    assert_eq!(body["running"], true);
    assert_eq!(body["lastRun"]["id"], active_id);
    assert!(body["lastRun"]["endedAt"].is_null());
    drop(guard);
}
