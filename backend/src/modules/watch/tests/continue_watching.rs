use super::*;

#[tokio::test]
async fn continue_watching_includes_only_in_progress_available() {
    let app = TestApp::new().await;
    insert_media(
        &app.pool,
        Seed::new(1, "movie", "In Progress").created("2024-01-01 00:00:00"),
    )
    .await;
    insert_media(&app.pool, Seed::new(2, "movie", "Watched")).await;
    insert_media(&app.pool, Seed::new(3, "movie", "Almost Done")).await;
    insert_media(&app.pool, Seed::new(4, "movie", "Just Started")).await;
    insert_media(&app.pool, Seed::new(5, "movie", "No Duration")).await;
    insert_media(&app.pool, Seed::new(6, "movie", "Missing").unavailable()).await;

    insert_watch_state(
        &app.pool,
        1,
        50.0,
        Some(100.0),
        "watching",
        false,
        "2024-02-03 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        2,
        100.0,
        Some(100.0),
        "watched",
        false,
        "2024-02-06 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        3,
        96.0,
        Some(100.0),
        "watching",
        false,
        "2024-02-05 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        4,
        0.0,
        Some(100.0),
        "watching",
        false,
        "2024-02-04 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        5,
        50.0,
        None,
        "watching",
        false,
        "2024-02-02 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        6,
        50.0,
        Some(100.0),
        "watching",
        false,
        "2024-02-01 00:00:00",
    )
    .await;

    let (status, body) = app.get("/api/continue-watching").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(continue_ids(&body), vec![1]);

    let item = &body["items"][0];
    assert_eq!(item["media"]["id"], 1);
    assert_eq!(item["media"]["title"], "In Progress");
    assert_eq!(
        item["media"]["thumbnailUrl"],
        "/api/media/1/thumbnail?v=0-0-20240101000000"
    );
    assert_eq!(item["media"]["progressPct"], 50.0);
    assert_eq!(item["media"]["watchStatus"], "watching");
    assert_eq!(item["positionSecs"], 50.0);
    assert_eq!(item["durationSecs"], 100.0);
    assert_eq!(item["progressPct"], 50.0);
    assert_eq!(item["updatedAt"], "2024-02-03T00:00:00Z");
}

#[tokio::test]
async fn continue_watching_respects_limit_and_order() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Oldest")).await;
    insert_media(&app.pool, Seed::new(2, "movie", "Middle")).await;
    insert_media(&app.pool, Seed::new(3, "movie", "Newest")).await;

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
        2,
        10.0,
        Some(100.0),
        "watching",
        false,
        "2024-02-02 00:00:00",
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

    let (status, body) = app.get("/api/continue-watching").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(continue_ids(&body), vec![3, 2, 1]);

    let (status, body) = app.get("/api/continue-watching?limit=2").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(continue_ids(&body), vec![3, 2]);

    let (status, body) = app.get("/api/continue-watching?limit=1").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(continue_ids(&body), vec![3]);
}

#[tokio::test]
async fn continue_watching_rejects_invalid_query() {
    let app = TestApp::new().await;

    for uri in [
        "/api/continue-watching?limit=0",
        "/api/continue-watching?limit=51",
        "/api/continue-watching?limit=abc",
        "/api/continue-watching?excludeContainerIds=abc",
        "/api/continue-watching?excludeContainerIds=0",
    ] {
        let (status, body) = app.get(uri).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "uri {uri}");
        assert_eq!(body["error"], "bad_request", "uri {uri}");
    }

    let (status, body) = app.get("/api/continue-watching?limit=50").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["items"], json!([]));
}

#[tokio::test]
async fn continue_watching_expands_container_to_latest_watching_episode() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(10, "series", "Show").container()).await;
    insert_media(
        &app.pool,
        Seed::new(11, "series", "Episode 1").episode(1, 10),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(12, "series", "Episode 2")
            .episode(2, 10)
            .created("2024-01-12 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(13, "series", "Episode 3").episode(3, 10),
    )
    .await;

    insert_watch_state(
        &app.pool,
        10,
        10.0,
        Some(1000.0),
        "watching",
        false,
        "2024-02-01 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        11,
        300.0,
        Some(1000.0),
        "watching",
        false,
        "2024-02-02 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        12,
        500.0,
        Some(1000.0),
        "watching",
        false,
        "2024-02-05 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        13,
        1000.0,
        Some(1000.0),
        "watched",
        false,
        "2024-02-06 00:00:00",
    )
    .await;

    let (status, body) = app.get("/api/continue-watching").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(continue_ids(&body), vec![12, 11]);

    let item = &body["items"][0];
    assert_eq!(item["media"]["id"], 12);
    assert_eq!(item["media"]["title"], "Episode 2");
    assert_eq!(item["media"]["parentId"], 10);
    assert_eq!(item["media"]["episodeNumber"], 2);
    assert_eq!(item["media"]["isContainer"], false);
    assert_eq!(
        item["media"]["thumbnailUrl"],
        "/api/media/12/thumbnail?v=0-0-20240112000000"
    );
    assert_eq!(item["positionSecs"], 500.0);
    assert_eq!(item["durationSecs"], 1000.0);
    assert_eq!(item["progressPct"], 50.0);
    assert_eq!(item["updatedAt"], "2024-02-05T00:00:00Z");
}

#[tokio::test]
async fn continue_watching_excludes_container_subtree() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(10, "series", "Parent").container()).await;
    insert_media(
        &app.pool,
        Seed::new(20, "series", "Child Container")
            .container()
            .child_of(10),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(21, "series", "Nested Episode").episode(1, 20),
    )
    .await;
    insert_media(&app.pool, Seed::new(30, "series", "Other Show").container()).await;
    insert_media(
        &app.pool,
        Seed::new(31, "series", "Other Episode").episode(1, 30),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(40, "movie", "Direct Movie").child_of(10),
    )
    .await;

    insert_watch_state(
        &app.pool,
        10,
        10.0,
        Some(1000.0),
        "watching",
        false,
        "2024-02-01 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        20,
        20.0,
        Some(1000.0),
        "watching",
        false,
        "2024-02-02 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        21,
        300.0,
        Some(1000.0),
        "watching",
        false,
        "2024-02-05 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        31,
        400.0,
        Some(1000.0),
        "watching",
        false,
        "2024-02-04 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        40,
        50.0,
        Some(1000.0),
        "watching",
        false,
        "2024-02-03 00:00:00",
    )
    .await;

    let (status, body) = app.get("/api/continue-watching").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(continue_ids(&body), vec![21, 31, 40]);

    let (status, body) = app
        .get("/api/continue-watching?excludeContainerIds=20&excludeContainerIds=20")
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(continue_ids(&body), vec![31, 40]);

    let (status, body) = app
        .get("/api/continue-watching?excludeContainerIds=10")
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(continue_ids(&body), vec![31]);
}

#[tokio::test]
async fn continue_watching_excludes_container_without_watching_episode() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(10, "series", "Show").container()).await;
    insert_media(
        &app.pool,
        Seed::new(11, "series", "Episode 1").episode(1, 10),
    )
    .await;
    insert_media(&app.pool, Seed::new(99, "series", "Other Show").container()).await;
    insert_media(
        &app.pool,
        Seed::new(20, "series", "Direct Episode").episode(1, 99),
    )
    .await;

    insert_watch_state(
        &app.pool,
        10,
        10.0,
        Some(1000.0),
        "watching",
        false,
        "2024-02-03 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        11,
        1000.0,
        Some(1000.0),
        "watched",
        false,
        "2024-02-04 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        20,
        100.0,
        Some(1000.0),
        "watching",
        false,
        "2024-02-02 00:00:00",
    )
    .await;

    let (status, body) = app.get("/api/continue-watching").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(continue_ids(&body), vec![20]);
}
