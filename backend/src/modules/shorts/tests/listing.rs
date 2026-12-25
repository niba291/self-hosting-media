use super::*;

#[tokio::test]
async fn shorts_lists_available_shorts_and_videos_in_default_order() {
    let app = TestApp::new().await;
    insert_media(
        &app.pool,
        Seed::new(1, "short", "First").created("2024-01-01 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(2, "short", "Second").created("2024-01-03 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(3, "short", "Third").created("2024-01-03 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(4, "movie", "A Movie")
            .without_duration()
            .created("2024-01-04 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(5, "short", "Missing")
            .unavailable()
            .created("2024-01-05 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(6, "video", "Clip")
            .duration(120.0)
            .created("2024-01-06 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(7, "video", "Collection")
            .container()
            .created("2024-01-07 00:00:00"),
    )
    .await;
    insert_watch_state(&app.pool, 2, 30.0, 60.0, "watching").await;

    let (status, body) = app.get("/api/shorts").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["total"], 4);
    assert_eq!(body["page"], 1);
    assert_eq!(body["pageSize"], 10);
    assert_eq!(body["hasMore"], false);
    assert_eq!(item_ids(&body), vec![6, 3, 2, 1]);

    let first = &body["items"][0];
    assert_eq!(first["durationSecs"], 120.0);
    assert_eq!(
        first["thumbnailUrl"],
        "/api/media/6/thumbnail?v=0-0-20240106000000"
    );
    assert_eq!(first["tags"], json!([]));

    let second = &body["items"][2];
    assert_eq!(second["progressPct"], 50.0);
    assert_eq!(second["watchStatus"], "watching");
}

#[tokio::test]
async fn shorts_respects_duration_boundary_and_eligibility() {
    let app = TestApp::new().await;
    insert_media(
        &app.pool,
        Seed::new(1, "short", "Under Limit")
            .duration(479.0)
            .created("2024-01-01 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(2, "short", "At Limit")
            .duration(480.0)
            .created("2024-01-02 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(3, "video", "Long")
            .duration(600.0)
            .created("2024-01-03 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(4, "short", "No Duration")
            .without_duration()
            .created("2024-01-04 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(5, "short", "Unavailable")
            .duration(30.0)
            .unavailable()
            .created("2024-01-05 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(6, "video", "Container")
            .duration(30.0)
            .container()
            .created("2024-01-06 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(7, "video", "Included Video")
            .duration(120.0)
            .created("2023-12-31 00:00:00"),
    )
    .await;

    let (status, body) = app.get("/api/shorts").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 2);
    assert_eq!(item_ids(&body), vec![1, 7]);
}

#[tokio::test]
async fn shorts_excludes_container_subtree() {
    let app = TestApp::new().await;
    insert_media(
        &app.pool,
        Seed::new(10, "video", "short")
            .container()
            .created("2024-01-01 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(20, "video", "tag-main")
            .container()
            .child_of(10)
            .created("2024-01-02 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(21, "short", "tag-1")
            .child_of(20)
            .created("2024-01-03 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(22, "short", "tag-2")
            .child_of(10)
            .created("2024-01-04 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(30, "video", "tag-other")
            .container()
            .created("2024-01-05 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(31, "short", "tag-other Clip")
            .child_of(30)
            .created("2024-01-06 00:00:00"),
    )
    .await;

    let (status, body) = app.get("/api/shorts?excludeContainerIds=20").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["total"], 2);
    assert_eq!(item_ids(&body), vec![31, 22]);

    let (status, body) = app
        .get("/api/shorts?excludeContainerIds=10&excludeContainerIds=10")
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["total"], 1);
    assert_eq!(item_ids(&body), vec![31]);

    let (status, body) = app
        .get("/api/shorts?excludeContainerIds=20&seed=feed-42&page=1&pageSize=10")
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["total"], 2);
    assert_eq!(item_ids(&body), vec![31, 22]);
}

#[tokio::test]
async fn shorts_paginate_with_total_and_has_more() {
    let app = TestApp::new().await;
    for index in 1..=5 {
        insert_media(
            &app.pool,
            Seed::new(index, "short", &format!("Short {index}"))
                .created(&format!("2024-01-0{index} 00:00:00")),
        )
        .await;
    }

    let (status, body) = app.get("/api/shorts?pageSize=2&page=1").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 5);
    assert_eq!(body["hasMore"], true);
    assert_eq!(item_ids(&body), vec![5, 4]);

    let (status, body) = app.get("/api/shorts?pageSize=2&page=3").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 5);
    assert_eq!(body["hasMore"], false);
    assert_eq!(item_ids(&body), vec![1]);

    let (status, body) = app.get("/api/shorts?pageSize=2&page=4").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["hasMore"], false);
    assert_eq!(item_ids(&body), Vec::<i64>::new());

    let (status, body) = app.get("/api/shorts?pageSize=30").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(item_ids(&body).len(), 5);
}

#[tokio::test]
async fn shorts_rejects_invalid_query() {
    let app = TestApp::new().await;

    for uri in [
        "/api/shorts?page=0",
        "/api/shorts?page=-1",
        "/api/shorts?page=abc",
        "/api/shorts?pageSize=0",
        "/api/shorts?pageSize=31",
        "/api/shorts?pageSize=xyz",
        "/api/shorts?excludeContainerIds=abc",
        "/api/shorts?excludeContainerIds=0",
        "/api/shorts?excludeContainerIds=-5",
    ] {
        let (status, body) = app.get(uri).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "uri {uri}");
        assert_eq!(body["error"], "bad_request", "uri {uri}");
    }
}
