use super::*;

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
    assert_eq!(
        body["thumbnailUrl"],
        "/api/media/10/thumbnail?v=0-1234-20240101000000"
    );
    assert_eq!(
        body["posterUrl"],
        "/api/media/10/thumbnail?v=0-1234-20240101000000"
    );
    assert_eq!(
        body["backdropUrl"],
        "/api/media/10/banner?v=0-1234-20240101000000"
    );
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
    assert_eq!(
        episodes[0]["thumbnailUrl"],
        "/api/media/11/thumbnail?v=0-0-20240105000000"
    );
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
    assert_eq!(
        body["thumbnailUrl"],
        "/api/media/11/thumbnail?v=0-0-20240105000000"
    );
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
        Seed::new(1, "movie", "Movie").path("folders/tag-movies/Movie.2021/Movie.mkv"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(10, "series", "Show")
            .container()
            .path("folders/collection-a/Show"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(11, "series", "Ep")
            .episode(1, 10)
            .path("folders/collection-a/Show/ep1.mkv"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(2, "short", "Clip").path("folders/collection-b/clip.mp4"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(3, "video", "Long").path("folders/collection-c/misc/long.mp4"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(4, "video", "Loose").path("folders/loose.mp4"),
    )
    .await;
    insert_media(&app.pool, Seed::new(5, "movie", "Root").path("root.mp4")).await;

    let (status, body) = app.get("/api/library?folder=folders/collection-a").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sorted_ids(&body), vec![10]);

    let (status, body) = app.get("/api/library?folder=__root__").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sorted_ids(&body), vec![5]);

    let (status, body) = app.get("/api/library?folder=folders").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sorted_ids(&body), vec![4]);

    let (status, body) = app.get("/api/library?folder=folders/tag-movies").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sorted_ids(&body), vec![1]);
}
