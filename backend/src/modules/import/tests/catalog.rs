use super::*;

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
    let special_id = env
        .media_id("Series/Frieren/Season 1/Frieren.S01E00.mkv")
        .await;

    let (clip_parent, clip_duration, clip_size, clip_mtime, clip_available): (
        Option<i64>,
        Option<f64>,
        Option<i64>,
        Option<i64>,
        i64,
    ) = sqlx::query_as(
        "SELECT parent_id, duration_secs, size_bytes, mtime, available FROM media WHERE id = ?",
    )
    .bind(clip_id)
    .fetch_one(&env.pool)
    .await
    .unwrap();
    assert_eq!(clip_parent, Some(collection_id));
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
    let mut expected_ids = vec![clip_id, special_id];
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
