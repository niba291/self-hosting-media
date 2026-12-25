use super::*;

#[tokio::test]
async fn list_filters_by_tag_and_query() {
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
        Seed::new(2, "series", "tag-other Fantasy")
            .description("Magic school")
            .created("2024-01-01 00:00:02"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(3, "movie", "Fantasy Three")
            .description("Third fantasy")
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

    let (status, body) = app.get("/api/media?tag=fantasy&q=FANTASY").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 3);
    assert_eq!(sorted_ids(&body), vec![1, 2, 3]);

    let (status, body) = app.get("/api/media?tag=fantasy&tag=drama").await;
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
async fn list_orders_by_favorited_time() {
    let app = TestApp::new().await;
    for index in 1..=3 {
        insert_media(
            &app.pool,
            Seed::new(index, "movie", &format!("Movie {index}"))
                .created(&format!("2024-01-0{index} 00:00:00")),
        )
        .await;
        insert_watch_state(
            &app.pool,
            index,
            0.0,
            None,
            "none",
            true,
            "2024-02-01 00:00:00",
        )
        .await;
    }
    for (id, favorited_at) in [
        (1, "2024-03-01 10:00:00.000"),
        (2, "2024-03-03 10:00:00.000"),
        (3, "2024-03-02 10:00:00.000"),
    ] {
        sqlx::query("UPDATE watch_state SET favorited_at = ? WHERE media_id = ?")
            .bind(favorited_at)
            .bind(id)
            .execute(&app.pool)
            .await
            .unwrap();
    }

    let (status, body) = app
        .get("/api/media?favorite=true&sort=favorited&order=desc")
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(titles(&body), vec!["Movie 2", "Movie 3", "Movie 1"]);

    let (status, body) = app
        .get("/api/media?favorite=true&sort=favorited&order=asc")
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(titles(&body), vec!["Movie 1", "Movie 3", "Movie 2"]);
}

#[tokio::test]
async fn list_rejects_invalid_filter_values() {
    let app = TestApp::new().await;
    for uri in [
        "/api/media?status=paused",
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
    assert_eq!(
        unavailable["thumbnailUrl"],
        "/api/media/1/thumbnail?v=0-0-20240101000000"
    );

    let (status, body) = app.get("/api/media?includeContainers=false").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 1);
    assert_eq!(sorted_ids(&body), vec![1]);

    let (status, body) = app.get("/api/media/1").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["available"], false);
}
