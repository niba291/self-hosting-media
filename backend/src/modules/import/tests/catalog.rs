use super::*;

#[tokio::test]
async fn import_creates_scan_catalog_hierarchy_tags_and_sidecars() {
    let env = TestEnv::new().await;
    create_sample_media(&env);

    let result = env.import().await.expect("import should succeed");
    assert_eq!(result.found, 13);
    assert_eq!(result.created, 13);
    assert_eq!(result.updated, 0);
    assert_eq!(result.removed, 0);
    assert_eq!(result.expanded, 5);
    assert_eq!(result.warnings, 0);
    assert!(result.run_id > 0);

    let folders_id = env.media_id("folders").await;
    let collection_id = env.media_id("folders/tag-main/tag-1").await;
    let clip_id = env.media_id("folders/tag-main/tag-1/clip-01.mp4").await;
    let series_id = env.media_id("collection-a/Show").await;
    let season_id = env.media_id("collection-a/Show/Season 1").await;
    let episode_id = env
        .media_id("collection-a/Show/Season 1/Episode.S01E01.mkv")
        .await;
    let movie_id = env.media_id("collection-b/Movie.2021.mkv").await;

    let (collection_parent, collection_title): (Option<i64>, String) =
        sqlx::query_as("SELECT parent_id, title FROM media WHERE id = ?")
            .bind(collection_id)
            .fetch_one(&env.pool)
            .await
            .unwrap();
    assert_eq!(
        collection_parent,
        Some(env.media_id("folders/tag-main").await)
    );
    assert_eq!(collection_title, "tag-1");
    assert_ne!(collection_parent, Some(folders_id));

    let (clip_parent, clip_title, clip_duration, clip_size, clip_available): (
        Option<i64>,
        String,
        Option<f64>,
        Option<i64>,
        i64,
    ) = sqlx::query_as(
        "SELECT parent_id, title, duration_secs, size_bytes, available FROM media WHERE id = ?",
    )
    .bind(clip_id)
    .fetch_one(&env.pool)
    .await
    .unwrap();
    assert_eq!(clip_parent, Some(collection_id));
    assert_eq!(clip_title, "clip-01");
    assert_eq!(clip_duration, None);
    assert_eq!(clip_size, Some(b"clip-bytes".len() as i64));
    assert_eq!(clip_available, 1);
    assert_eq!(
        env.tags_of(clip_id).await,
        vec![
            "folders".to_string(),
            "tag-1".to_string(),
            "tag-main".to_string()
        ]
    );

    let (episode_parent, episode_title): (Option<i64>, String) =
        sqlx::query_as("SELECT parent_id, title FROM media WHERE id = ?")
            .bind(episode_id)
            .fetch_one(&env.pool)
            .await
            .unwrap();
    assert_eq!(episode_parent, Some(season_id));
    assert_eq!(episode_title, "Episode S01E01");

    let movie_title: String = sqlx::query_scalar("SELECT title FROM media WHERE id = ?")
        .bind(movie_id)
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(movie_title, "Movie 2021");
    assert_eq!(
        env.tags_of(movie_id).await,
        vec!["collection-b".to_string()]
    );

    let (status, body) = env.get("/api/library").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 4);

    let (status, body) = env.get(&format!("/api/library/{series_id}")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["episodeCount"], 1);
    assert_eq!(body["seasonCount"], 1);
    let seasons = body["seasons"].as_array().unwrap();
    assert_eq!(seasons.len(), 1);
    assert_eq!(seasons[0]["seasonNumber"], 1);

    let (status, body) = env.get("/api/tags").await;
    assert_eq!(status, StatusCode::OK);
    let tags = body["items"].as_array().unwrap();
    let tag_main = tags
        .iter()
        .find(|tag| tag["name"] == "tag-main")
        .expect("tag-main tag should exist");
    assert_eq!(tag_main["count"], 3);
}

#[tokio::test]
async fn replacing_sidecar_artwork_changes_artwork_url() {
    let env = TestEnv::new().await;
    create_sample_media(&env);
    env.import().await.expect("first import should succeed");

    let clip_id = env.media_id("folders/tag-main/tag-1/clip-01.mp4").await;
    let (_, first) = env.get(&format!("/api/media/{clip_id}")).await;
    let first_url = first["thumbnailUrl"]
        .as_str()
        .expect("thumbnail url")
        .to_string();

    tokio::time::sleep(Duration::from_secs(1)).await;
    env.file("folders/tag-main/tag-1/poster.jpg", b"replaced-poster");
    env.import().await.expect("second import should succeed");

    let (_, second) = env.get(&format!("/api/media/{clip_id}")).await;
    let second_url = second["thumbnailUrl"]
        .as_str()
        .expect("thumbnail url")
        .to_string();
    assert_ne!(second_url, first_url);
    assert!(second_url.contains("/thumbnail?v="));
}

#[tokio::test]
async fn reimport_preserves_manual_description_and_tags() {
    let env = TestEnv::new().await;
    create_sample_media(&env);
    env.import().await.expect("first import should succeed");

    let clip_id = env.media_id("folders/tag-main/tag-1/clip-01.mp4").await;
    let collection_id = env.media_id("folders/tag-main/tag-1").await;

    let (status, body) = env
        .request(
            Method::PATCH,
            &format!("/api/media/{clip_id}"),
            Some(json!({
                "description": "Nota manual del clip",
                "tags": ["manual-clip", "tag-1"]
            })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        body["tags"],
        json!(["folders", "manual-clip", "tag-1", "tag-main"])
    );

    let (status, body) = env
        .request(
            Method::PATCH,
            &format!("/api/library/{collection_id}"),
            Some(json!({
                "description": "Sinopsis manual de la colección",
                "tags": ["clasico"]
            })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let result = env.import().await.expect("reimport should succeed");
    assert_eq!(result.updated, 13);

    let clip_description: Option<String> =
        sqlx::query_scalar("SELECT description FROM media WHERE id = ?")
            .bind(clip_id)
            .fetch_one(&env.pool)
            .await
            .unwrap();
    assert_eq!(clip_description.as_deref(), Some("Nota manual del clip"));
    assert_eq!(
        env.tags_of(clip_id).await,
        vec![
            "folders".to_string(),
            "manual-clip".to_string(),
            "tag-1".to_string(),
            "tag-main".to_string()
        ]
    );
    let clip_sources: Vec<(String, String)> = sqlx::query_as(
        "SELECT t.name, mt.source FROM media_tags mt JOIN tags t ON t.id = mt.tag_id \
         WHERE mt.media_id = ? ORDER BY t.name",
    )
    .bind(clip_id)
    .fetch_all(&env.pool)
    .await
    .unwrap();
    assert_eq!(
        clip_sources,
        vec![
            ("folders".to_string(), "scan".to_string()),
            ("manual-clip".to_string(), "manual".to_string()),
            ("tag-1".to_string(), "manual".to_string()),
            ("tag-main".to_string(), "scan".to_string())
        ]
    );

    let collection_description: Option<String> =
        sqlx::query_scalar("SELECT description FROM media WHERE id = ?")
            .bind(collection_id)
            .fetch_one(&env.pool)
            .await
            .unwrap();
    assert_eq!(
        collection_description.as_deref(),
        Some("Sinopsis manual de la colección")
    );
    assert_eq!(
        env.tags_of(collection_id).await,
        vec![
            "clasico".to_string(),
            "folders".to_string(),
            "tag-1".to_string(),
            "tag-main".to_string()
        ]
    );
}

#[tokio::test]
async fn moving_video_preserves_metadata_and_watch_state() {
    let env = TestEnv::new().await;
    create_sample_media(&env);
    env.import().await.expect("first import should succeed");

    let clip_id = env.media_id("folders/tag-main/tag-1/clip-01.mp4").await;
    let (status, body) = env
        .request(
            Method::PATCH,
            &format!("/api/media/{clip_id}"),
            Some(json!({
                "description": "Nota del clip",
                "links": ["https://example.com/clip"],
                "tags": ["manual-clip"]
            })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = env
        .request(
            Method::PUT,
            &format!("/api/media/{clip_id}/watch-state"),
            Some(json!({ "positionSecs": 12.0, "durationSecs": 42.5 })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = env
        .request(
            Method::PATCH,
            &format!("/api/media/{clip_id}/watch-state"),
            Some(json!({ "favorite": true })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    std::fs::rename(
        env.root.join("folders/tag-main/tag-1/clip-01.mp4"),
        env.root.join("collection-c/clip-moved.mp4"),
    )
    .unwrap();
    let result = env.import().await.expect("second import should succeed");
    assert_eq!(result.created, 0);
    assert_eq!(result.updated, 13);
    assert_eq!(result.removed, 0);

    let moved_id = env.media_id("collection-c/clip-moved.mp4").await;
    assert_eq!(moved_id, clip_id);
    let (status, body) = env.get(&format!("/api/media/{moved_id}")).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["title"], "clip-moved");
    assert_eq!(body["description"], "Nota del clip");
    assert_eq!(body["links"], json!(["https://example.com/clip"]));
    assert_eq!(body["tags"], json!(["collection-c", "manual-clip"]));
    assert_eq!(body["watchState"]["positionSecs"], 12.0);
    assert_eq!(body["watchState"]["favorite"], true);
}

#[tokio::test]
async fn second_import_preserves_ids_created_at_and_watch_state() {
    let env = TestEnv::new().await;
    create_sample_media(&env);
    env.import().await.expect("first import should succeed");

    let clip_id = env.media_id("folders/tag-main/tag-1/clip-01.mp4").await;
    let clip_created_at: String = sqlx::query_scalar("SELECT created_at FROM media WHERE id = ?")
        .bind(clip_id)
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

    env.file("collection-b/Extra.2016.mkv", b"extra");
    let result = env.import().await.expect("second import should succeed");
    assert_eq!(result.found, 14);
    assert_eq!(result.created, 1);
    assert_eq!(result.updated, 13);
    assert_eq!(result.removed, 0);
    assert_eq!(result.expanded, 6);

    let same_clip_id = env.media_id("folders/tag-main/tag-1/clip-01.mp4").await;
    assert_eq!(same_clip_id, clip_id);
    let created_after: String = sqlx::query_scalar("SELECT created_at FROM media WHERE id = ?")
        .bind(clip_id)
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(created_after, clip_created_at);

    let (status, body) = env.get(&format!("/api/media/{clip_id}")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["watchState"]["positionSecs"], 10.0);
    assert_eq!(body["watchState"]["status"], "watching");

    let (status, body) = env.get("/api/continue-watching").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["items"][0]["media"]["id"], clip_id);

    let hashes: Vec<String> = sqlx::query_scalar("SELECT source_hash FROM import_runs ORDER BY id")
        .fetch_all(&env.pool)
        .await
        .unwrap();
    assert_eq!(hashes.len(), 2);
    assert_eq!(hashes[0].len(), 64);
    assert_eq!(hashes[1].len(), 64);
    assert_ne!(hashes[0], hashes[1]);
}

#[tokio::test]
async fn removing_items_deletes_rows_and_empty_scan_is_refused() {
    let env = TestEnv::new().await;
    create_sample_media(&env);
    env.import().await.expect("first import should succeed");

    let movie_id = env.media_id("collection-b/Movie.2021.mkv").await;
    let (status, _) = env
        .request(
            Method::PUT,
            &format!("/api/media/{movie_id}/watch-state"),
            Some(json!({ "positionSecs": 30.0, "durationSecs": 100.0 })),
        )
        .await;
    assert_eq!(status, StatusCode::OK);

    std::fs::remove_file(env.root.join("collection-b/Movie.2021.mkv")).unwrap();
    let result = env.import().await.expect("import should succeed");
    assert_eq!(result.removed, 1);
    assert_eq!(result.found, 12);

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

    let media_before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    let runs_before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM import_runs")
        .fetch_one(&env.pool)
        .await
        .unwrap();

    for entry in std::fs::read_dir(&env.root).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            std::fs::remove_dir_all(path).unwrap();
        } else {
            std::fs::remove_file(path).unwrap();
        }
    }

    let error = env
        .import()
        .await
        .expect_err("empty scan over an existing library should be refused");
    assert_eq!(error.code(), "internal");
    assert!(error.to_string().contains("empty scan"));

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

    let (status, body) = env.get("/api/library").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 4);
}

#[tokio::test]
async fn reimport_removes_orphan_tags() {
    let env = TestEnv::new().await;
    create_sample_media(&env);
    env.import().await.expect("first import should succeed");

    let tag_before: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM tags WHERE name = 'collection-b'")
            .fetch_one(&env.pool)
            .await
            .unwrap();
    assert_eq!(tag_before, 1);

    std::fs::remove_dir_all(env.root.join("collection-b")).unwrap();
    env.import().await.expect("reimport should succeed");

    let tag_after: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM tags WHERE name = 'collection-b'")
            .fetch_one(&env.pool)
            .await
            .unwrap();
    assert_eq!(tag_after, 0);
}

#[tokio::test]
async fn empty_scan_on_fresh_library_succeeds() {
    let env = TestEnv::new().await;
    let result = env.import().await.expect("empty library should import");
    assert_eq!(result.found, 0);
    assert_eq!(result.removed, 0);
}

#[cfg(unix)]
#[tokio::test]
async fn unreadable_subdirectory_preserves_library() {
    use std::os::unix::fs::PermissionsExt;

    let env = TestEnv::new().await;
    create_sample_media(&env);
    env.import().await.expect("first import should succeed");

    let media_before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    let locked = env.root.join("collection-a");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::read_dir(&locked).is_ok() {
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
        return;
    }

    let error = env
        .import()
        .await
        .expect_err("unreadable directory should fail the scan");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(error.code(), "internal");
    assert!(error.to_string().contains("scan directory unreadable"));

    let media_after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    let runs: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM import_runs")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(media_after, media_before);
    assert_eq!(runs, 1);
}

#[tokio::test]
async fn missing_scan_root_reports_error_and_preserves_library() {
    let env = TestEnv::new().await;
    create_sample_media(&env);
    env.import().await.expect("first import should succeed");

    let media_before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    let runs_before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM import_runs")
        .fetch_one(&env.pool)
        .await
        .unwrap();

    std::fs::remove_dir_all(&env.root).unwrap();
    let error = env.import().await.expect_err("import should fail");
    assert_eq!(error.code(), "internal");
    assert!(error.to_string().contains("scan root unavailable"));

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
async fn concurrent_import_returns_conflict() {
    let env = TestEnv::new().await;
    create_sample_media(&env);

    let guard = env
        .state
        .import_runtime()
        .try_start()
        .expect("test should acquire import guard");

    let error = env
        .import()
        .await
        .expect_err("import should be rejected while another is running");
    assert!(matches!(error, AppError::Conflict(_)));

    drop(guard);
    let result = env.import().await.expect("import should succeed");
    assert_eq!(result.created, 13);
}

#[tokio::test]
async fn clears_thumbnail_cache_when_configured() {
    let env = TestEnv::new().await;
    create_sample_media(&env);
    std::fs::write(env.cache.join("stale.jpg"), b"stale").unwrap();
    std::fs::create_dir_all(env.cache.join("nested")).unwrap();
    std::fs::write(env.cache.join("nested/also.jpg"), b"stale").unwrap();

    env.import().await.expect("import should succeed");
    assert!(!env.cache.join("stale.jpg").exists());
    assert!(!env.cache.join("nested").exists());

    let env_keep = TestEnv::with_clear_cache(false).await;
    create_sample_media(&env_keep);
    std::fs::write(env_keep.cache.join("keep.jpg"), b"keep").unwrap();
    env_keep.import().await.expect("import should succeed");
    assert!(env_keep.cache.join("keep.jpg").exists());
}

#[tokio::test]
async fn removed_endpoints_and_media_edits() {
    let env = TestEnv::new().await;
    create_sample_media(&env);

    for (method, uri) in [
        (Method::POST, "/api/scan"),
        (Method::GET, "/api/scan/status"),
        (Method::POST, "/api/scan/status"),
    ] {
        let (status, body) = env.request(method, uri, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(body["error"], "not_found");
    }

    env.import().await.expect("import should succeed");

    let movie_id = env.media_id("collection-b/Movie.2021.mkv").await;
    let (status, body) = env
        .request(
            Method::PATCH,
            &format!("/api/media/{movie_id}"),
            Some(json!({ "description": "Changed synopsis" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["description"], "Changed synopsis");

    let (status, body) = env
        .request(Method::DELETE, &format!("/api/media/{movie_id}"), None)
        .await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(body["error"], "method_not_allowed");

    let (status, body) = env.get(&format!("/api/media/{movie_id}")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["title"], "Movie 2021");
    assert_eq!(body["description"], "Changed synopsis");
}
