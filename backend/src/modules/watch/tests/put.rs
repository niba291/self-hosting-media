use super::*;

#[tokio::test]
async fn put_transitions_none_watching_watched() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;

    let (status, body) = app
        .put(
            "/api/media/1/watch-state",
            json!({ "positionSecs": 500, "durationSecs": 1000 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["positionSecs"], 500.0);
    assert_eq!(body["durationSecs"], 1000.0);
    assert_eq!(body["status"], "watching");
    assert_eq!(body["favorite"], false);
    let updated_at = body["updatedAt"].as_str().expect("updatedAt");
    assert!(updated_at.contains('T'), "updatedAt {updated_at}");
    assert!(updated_at.ends_with('Z'), "updatedAt {updated_at}");

    let (status, body) = app
        .put(
            "/api/media/1/watch-state",
            json!({ "positionSecs": 960, "durationSecs": 1000 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["status"], "watched");
    assert_eq!(body["positionSecs"], 960.0);

    let (status, body) = app.get("/api/media/1").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["watchState"]["status"], "watched");
    assert_eq!(body["progressPct"], 96.0);
}

#[tokio::test]
async fn put_is_idempotent() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;

    let (status, first) = app
        .put(
            "/api/media/1/watch-state",
            json!({ "positionSecs": 300, "durationSecs": 900 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (status, second) = app
        .put(
            "/api/media/1/watch-state",
            json!({ "positionSecs": 300, "durationSecs": 900 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(first["positionSecs"], second["positionSecs"]);
    assert_eq!(first["durationSecs"], second["durationSecs"]);
    assert_eq!(first["status"], second["status"]);
    assert_eq!(first["favorite"], second["favorite"]);
    assert_eq!(watch_row_count(&app.pool, 1).await, 1);
}

#[tokio::test]
async fn put_below_five_seconds_creates_no_state() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;

    let (status, body) = app
        .put(
            "/api/media/1/watch-state",
            json!({ "positionSecs": 2, "durationSecs": 1000 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["status"], "none");
    assert_eq!(body["positionSecs"], 0.0);
    assert_eq!(body["durationSecs"], Value::Null);
    assert_eq!(body["favorite"], false);
    assert_eq!(watch_row_count(&app.pool, 1).await, 0);

    let (status, body) = app
        .put(
            "/api/media/1/watch-state",
            json!({ "positionSecs": 500, "durationSecs": 1000 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "watching");

    let (status, body) = app
        .put(
            "/api/media/1/watch-state",
            json!({ "positionSecs": 1, "durationSecs": 1000 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["positionSecs"], 500.0);
    assert_eq!(body["status"], "watching");
}

#[tokio::test]
async fn put_short_progress_and_threshold_boundary() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Short Progress")).await;
    insert_media(&app.pool, Seed::new(2, "movie", "At Threshold")).await;
    insert_media(&app.pool, Seed::new(3, "movie", "Below Threshold")).await;

    let (status, body) = app
        .put(
            "/api/media/1/watch-state",
            json!({ "positionSecs": 10, "durationSecs": 1000 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["status"], "watching");

    let (status, body) = app
        .put(
            "/api/media/2/watch-state",
            json!({ "positionSecs": 95, "durationSecs": 100 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "watched");

    let (status, body) = app
        .put(
            "/api/media/3/watch-state",
            json!({ "positionSecs": 94, "durationSecs": 100 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "watching");
}

#[tokio::test]
async fn put_does_not_downgrade_watched() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;

    let (status, _) = app
        .patch("/api/media/1/watch-state", json!({ "status": "watched" }))
        .await;
    assert_eq!(status, StatusCode::OK);

    let (status, body) = app
        .put(
            "/api/media/1/watch-state",
            json!({ "positionSecs": 100, "durationSecs": 1000 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["status"], "watched");
    assert_eq!(body["positionSecs"], 100.0);
}

#[tokio::test]
async fn put_rejects_invalid_bodies() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;

    for body in [
        json!({ "positionSecs": 10, "durationSecs": 0 }),
        json!({ "positionSecs": 10, "durationSecs": -5 }),
        json!({ "positionSecs": -1, "durationSecs": 100 }),
        json!({ "durationSecs": 100 }),
        json!({ "positionSecs": 10 }),
        json!({ "positionSecs": "10", "durationSecs": 100 }),
        json!({ "positionSecs": 10, "durationSecs": "100" }),
        json!({ "positionSecs": null, "durationSecs": 100 }),
    ] {
        let (status, response) = app.put("/api/media/1/watch-state", body.clone()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "body {body}");
        assert_eq!(response["error"], "bad_request", "body {body}");
    }
    assert_eq!(watch_row_count(&app.pool, 1).await, 0);
}

#[tokio::test]
async fn put_patch_missing_media_and_invalid_id() {
    let app = TestApp::new().await;

    let (status, body) = app
        .put(
            "/api/media/999/watch-state",
            json!({ "positionSecs": 10, "durationSecs": 100 }),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "not_found");

    let (status, body) = app
        .patch("/api/media/999/watch-state", json!({ "favorite": true }))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "not_found");

    let (status, body) = app
        .put(
            "/api/media/abc/watch-state",
            json!({ "positionSecs": 10, "durationSecs": 100 }),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"], "bad_request");
}
