use super::*;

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
