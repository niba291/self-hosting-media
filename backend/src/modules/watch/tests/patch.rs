use super::*;

#[tokio::test]
async fn patch_favorite_persists_without_prior_row() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;

    let (status, body) = app
        .patch("/api/media/1/watch-state", json!({ "favorite": true }))
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["favorite"], true);
    assert_eq!(body["status"], "none");
    assert_eq!(body["positionSecs"], 0.0);
    assert_eq!(body["durationSecs"], Value::Null);
    assert_eq!(watch_row_count(&app.pool, 1).await, 1);

    let (status, body) = app.get("/api/media/1").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["watchState"]["favorite"], true);
    assert_eq!(body["watchStatus"], "none");
}

#[tokio::test]
async fn patch_status_and_favorite_on_existing_row() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;
    insert_watch_state(
        &app.pool,
        1,
        500.0,
        Some(1000.0),
        "watching",
        false,
        "2024-02-01 00:00:00",
    )
    .await;

    let (status, body) = app
        .patch("/api/media/1/watch-state", json!({ "favorite": true }))
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["favorite"], true);
    assert_eq!(body["status"], "watching");
    assert_eq!(body["positionSecs"], 500.0);
    assert_eq!(body["durationSecs"], 1000.0);

    let (status, body) = app
        .patch("/api/media/1/watch-state", json!({ "status": "dropped" }))
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["status"], "dropped");
    assert_eq!(body["favorite"], true);
    assert_eq!(body["positionSecs"], 500.0);

    let (status, body) = app
        .patch("/api/media/1/watch-state", json!({ "favorite": false }))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["favorite"], false);
    assert_eq!(body["status"], "dropped");
}

#[tokio::test]
async fn patch_status_none_deletes_row() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;
    insert_watch_state(
        &app.pool,
        1,
        500.0,
        Some(1000.0),
        "watching",
        true,
        "2024-02-01 00:00:00",
    )
    .await;

    let (status, body) = app
        .patch("/api/media/1/watch-state", json!({ "status": "none" }))
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["status"], "none");
    assert_eq!(body["positionSecs"], 0.0);
    assert_eq!(body["durationSecs"], Value::Null);
    assert_eq!(body["favorite"], false);
    assert_eq!(watch_row_count(&app.pool, 1).await, 0);
}

#[tokio::test]
async fn patch_status_none_with_favorite_keeps_favorite_row() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;
    insert_watch_state(
        &app.pool,
        1,
        500.0,
        Some(1000.0),
        "watching",
        false,
        "2024-02-01 00:00:00",
    )
    .await;

    let (status, body) = app
        .patch(
            "/api/media/1/watch-state",
            json!({ "status": "none", "favorite": true }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["status"], "none");
    assert_eq!(body["favorite"], true);
    assert_eq!(body["positionSecs"], 0.0);
    assert_eq!(body["durationSecs"], Value::Null);
    assert_eq!(watch_row_count(&app.pool, 1).await, 1);
}

#[tokio::test]
async fn patch_favorite_tracks_favorited_at_only_when_added() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;

    let (status, _) = app
        .patch("/api/media/1/watch-state", json!({ "favorite": true }))
        .await;
    assert_eq!(status, StatusCode::OK);
    let favorite_at = |pool: sqlx::SqlitePool| async move {
        sqlx::query_scalar::<_, Option<String>>(
            "SELECT favorited_at FROM watch_state WHERE media_id = 1",
        )
        .fetch_one(&pool)
        .await
        .unwrap()
    };
    let initial = favorite_at(app.pool.clone())
        .await
        .expect("favorite should set favorited_at");

    sqlx::query(
        "UPDATE watch_state SET favorited_at = '2024-01-01 00:00:00.000' WHERE media_id = 1",
    )
    .execute(&app.pool)
    .await
    .unwrap();

    let (status, _) = app
        .patch("/api/media/1/watch-state", json!({ "status": "dropped" }))
        .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = app
        .put(
            "/api/media/1/watch-state",
            json!({ "positionSecs": 100, "durationSecs": 1000 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        favorite_at(app.pool.clone()).await.as_deref(),
        Some("2024-01-01 00:00:00.000")
    );

    let (status, _) = app
        .patch("/api/media/1/watch-state", json!({ "favorite": false }))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(favorite_at(app.pool.clone()).await, None);

    let (status, _) = app
        .patch("/api/media/1/watch-state", json!({ "favorite": true }))
        .await;
    assert_eq!(status, StatusCode::OK);
    let refavorited = favorite_at(app.pool.clone())
        .await
        .expect("favorite should set favorited_at again");
    assert_ne!(refavorited, "2024-01-01 00:00:00.000");
    assert!(!initial.is_empty());
}

#[tokio::test]
async fn patch_rejects_invalid_values() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;

    for body in [
        json!({ "status": "paused" }),
        json!({ "status": 123 }),
        json!({ "status": null }),
        json!({ "favorite": "yes" }),
        json!({ "favorite": null }),
    ] {
        let (status, response) = app.patch("/api/media/1/watch-state", body.clone()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "body {body}");
        assert_eq!(response["error"], "bad_request", "body {body}");
    }
    assert_eq!(watch_row_count(&app.pool, 1).await, 0);
}
