use super::*;

#[tokio::test]
async fn containers_lists_hierarchy_and_exclusion_hides_subtree_only() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Root Video")).await;
    insert_media(&app.pool, Seed::new(10, "video", "short").container()).await;
    insert_media(
        &app.pool,
        Seed::new(20, "video", "tag-main")
            .container()
            .child_without_number(10),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(21, "video", "tag-1")
            .container()
            .child_without_number(20),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(22, "video", "tag-3")
            .container()
            .child_without_number(20),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(23, "video", "tag-1 Short").child_without_number(21),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(24, "video", "tag-main Clip").child_without_number(20),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(30, "video", "tag-2")
            .container()
            .child_without_number(10),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(31, "video", "tag-2 Clip").child_without_number(30),
    )
    .await;
    insert_media(&app.pool, Seed::new(40, "video", "tag-other").container()).await;
    insert_media(
        &app.pool,
        Seed::new(41, "video", "tag-other Episode").child_without_number(40),
    )
    .await;

    insert_tag(&app.pool, 1, "hidden-tag").await;
    insert_tag(&app.pool, 2, "shared").await;
    insert_tag(&app.pool, 3, "visible-tag").await;
    attach_tag(&app.pool, 23, 1).await;
    attach_tag(&app.pool, 23, 2).await;
    attach_tag(&app.pool, 31, 2).await;
    attach_tag(&app.pool, 31, 3).await;

    let (status, body) = app.get("/api/library/containers").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    let containers = body["items"].as_array().expect("container items");
    let by_title = |title: &str| {
        containers
            .iter()
            .find(|item| item["title"] == title)
            .unwrap_or_else(|| panic!("container {title} should be listed"))
    };
    assert_eq!(by_title("short")["parentId"], Value::Null);
    assert_eq!(by_title("tag-main")["parentId"], 10);
    assert_eq!(by_title("tag-1")["parentId"], 20);
    assert_eq!(by_title("tag-3")["parentId"], 20);
    assert_eq!(by_title("tag-2")["parentId"], 10);
    assert_eq!(by_title("tag-other")["parentId"], Value::Null);
    assert_eq!(containers.len(), 6);

    let (status, body) = app.get("/api/media?excludeContainerIds=20").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["total"], 6);
    assert_eq!(sorted_ids(&body), vec![1, 10, 30, 31, 40, 41]);

    let (status, body) = app
        .get("/api/media?excludeContainerIds=20&excludeContainerIds=20")
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(sorted_ids(&body), vec![1, 10, 30, 31, 40, 41]);

    let (status, body) = app
        .get("/api/media?excludeContainerIds=10&excludeContainerIds=40")
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(sorted_ids(&body), vec![1]);

    let (status, body) = app.get("/api/library?excludeContainerIds=10").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(sorted_ids(&body), vec![1, 40]);

    let (status, body) = app
        .get("/api/library?q=tag-main&excludeContainerIds=20")
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["total"], 0);
    assert_eq!(sorted_ids(&body), Vec::<i64>::new());

    let (status, body) = app.get("/api/media?q=tag-1&excludeContainerIds=20").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["total"], 0);

    let (status, body) = app
        .get("/api/media?tag=shared&excludeContainerIds=20")
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(sorted_ids(&body), vec![31]);

    let (status, body) = app
        .get("/api/media?tag=hidden-tag&excludeContainerIds=20")
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["total"], 0);

    let (status, body) = app.get("/api/tags?excludeContainerIds=20").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    let tags: Vec<(&str, i64)> = body["items"]
        .as_array()
        .expect("tag items")
        .iter()
        .map(|item| {
            (
                item["name"].as_str().expect("tag name"),
                item["count"].as_i64().expect("tag count"),
            )
        })
        .collect();
    assert_eq!(tags, vec![("shared", 1), ("visible-tag", 1)]);

    let (status, body) = app.get("/api/tags").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    let tags: Vec<(&str, i64)> = body["items"]
        .as_array()
        .expect("tag items")
        .iter()
        .map(|item| {
            (
                item["name"].as_str().expect("tag name"),
                item["count"].as_i64().expect("tag count"),
            )
        })
        .collect();
    assert_eq!(
        tags,
        vec![("shared", 2), ("hidden-tag", 1), ("visible-tag", 1)]
    );

    for uri in [
        "/api/media?excludeContainerIds=abc",
        "/api/media?excludeContainerIds=0",
        "/api/library?excludeContainerIds=-1",
        "/api/tags?excludeContainerIds=abc",
        "/api/tags?excludeContainerIds=0",
    ] {
        let (status, body) = app.get(uri).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "uri {uri}");
        assert_eq!(body["error"], "bad_request", "uri {uri}");
    }
}

#[tokio::test]
async fn library_list_returns_only_entities_with_container_aggregates() {
    let app = TestApp::new().await;
    insert_media(
        &app.pool,
        Seed::new(1, "movie", "Solo Movie").created("2024-01-01 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(10, "series", "Show")
            .container()
            .created("2024-01-02 00:00:00"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(11, "series", "S1E1")
            .episode(1, 10)
            .season(1)
            .duration(600.0),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(12, "series", "S2E1")
            .episode(1, 10)
            .season(2)
            .duration(600.0),
    )
    .await;
    insert_watch_state(
        &app.pool,
        11,
        600.0,
        Some(600.0),
        "watched",
        false,
        "2024-02-01 00:00:00",
    )
    .await;
    insert_watch_state(
        &app.pool,
        12,
        300.0,
        Some(600.0),
        "watching",
        false,
        "2024-02-02 00:00:00",
    )
    .await;

    let (status, body) = app.get("/api/library").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 2);
    assert_eq!(sorted_ids(&body), vec![1, 10]);

    let show = body["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|item| item["id"] == 10)
        .expect("container should be listed");
    assert_eq!(show["isContainer"], true);
    assert_eq!(show["episodeCount"], 2);
    assert_eq!(show["seasonCount"], 2);
    assert_eq!(
        show["posterUrl"],
        "/api/media/10/thumbnail?v=0-0-20240102000000"
    );
    assert_eq!(
        show["backdropUrl"],
        "/api/media/10/banner?v=0-0-20240102000000"
    );
    assert_eq!(show["available"], true);
    assert_eq!(show["progressPct"], 75.0);
    assert_eq!(show["watchStatus"], "watching");

    let movie = body["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|item| item["id"] == 1)
        .expect("movie should be listed");
    assert_eq!(movie["episodeCount"], Value::Null);
    assert_eq!(movie["seasonCount"], Value::Null);
}

#[tokio::test]
async fn media_list_only_containers_returns_only_containers() {
    let app = TestApp::new().await;
    insert_tag(&app.pool, 1, "tag-1").await;
    insert_media(&app.pool, Seed::new(10, "video", "tag-1").container()).await;
    insert_media(
        &app.pool,
        Seed::new(11, "video", "Clip").child_without_number(10),
    )
    .await;
    attach_tag(&app.pool, 10, 1).await;
    attach_tag(&app.pool, 11, 1).await;

    let (status, body) = app.get("/api/media?tag=tag-1").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["total"], 2);

    let (status, body) = app.get("/api/media?tag=tag-1&onlyContainers=true").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["total"], 1);
    assert_eq!(body["items"][0]["id"], 10);
}

#[tokio::test]
async fn detail_nested_container_episode_includes_its_episode_count() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(10, "video", "tag-other").container()).await;
    insert_media(
        &app.pool,
        Seed::new(20, "video", "Nested")
            .container()
            .child_without_number(10),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(21, "video", "Episode 1").episode(1, 20),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(22, "video", "Episode 2").episode(2, 20),
    )
    .await;

    let (status, body) = app.get("/api/media/10").await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    let nested = body["episodes"]
        .as_array()
        .expect("episodes")
        .iter()
        .find(|episode| episode["id"] == 20)
        .expect("nested container episode");
    assert_eq!(nested["isContainer"], true);
    assert_eq!(nested["episodeCount"], 2);
    assert_eq!(nested["seasonCount"], 1);
}

#[tokio::test]
async fn library_detail_orders_unnumbered_episodes_newest_first() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(10, "video", "Collection").container()).await;
    insert_media(
        &app.pool,
        Seed::new(11, "video", "Oldest")
            .child_without_number(10)
            .created("2024-01-01T00:00:00Z"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(12, "video", "Newest")
            .child_without_number(10)
            .created("2024-03-01T00:00:00Z"),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(13, "video", "Middle")
            .child_without_number(10)
            .created("2024-02-01T00:00:00Z"),
    )
    .await;

    let (status, body) = app.get("/api/library/10").await;
    assert_eq!(status, StatusCode::OK, "body {body}");

    let episode_ids: Vec<i64> = body["episodes"]
        .as_array()
        .expect("episodes")
        .iter()
        .map(|episode| episode["id"].as_i64().expect("episode id"))
        .collect();
    assert_eq!(episode_ids, vec![12, 13, 11]);

    let season_episode_ids: Vec<i64> = body["seasons"][0]["episodes"]
        .as_array()
        .expect("season episodes")
        .iter()
        .map(|episode| episode["id"].as_i64().expect("episode id"))
        .collect();
    assert_eq!(season_episode_ids, vec![12, 13, 11]);
}

#[tokio::test]
async fn library_detail_groups_seasons_with_specials_last() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(10, "series", "Show").container()).await;
    insert_media(
        &app.pool,
        Seed::new(11, "series", "S2E1").episode(1, 10).season(2),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(12, "series", "OVA").episode(1, 10).season(0),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(13, "series", "S1E1").episode(1, 10).season(1),
    )
    .await;
    insert_media(
        &app.pool,
        Seed::new(14, "series", "S1E2").episode(2, 10).season(1),
    )
    .await;
    sqlx::query(
        "INSERT INTO seasons (series_id, season_number, title) VALUES (10, 2, 'Segunda parte')",
    )
    .execute(&app.pool)
    .await
    .expect("season title should insert");

    for uri in ["/api/library/10", "/api/media/10"] {
        let (status, body) = app.get(uri).await;
        assert_eq!(status, StatusCode::OK, "uri {uri}");
        let seasons = body["seasons"].as_array().expect("seasons");
        let numbers: Vec<i64> = seasons
            .iter()
            .map(|season| season["seasonNumber"].as_i64().expect("season number"))
            .collect();
        assert_eq!(numbers, vec![1, 2, 0], "uri {uri}");
        assert_eq!(seasons[1]["title"], "Segunda parte");
        let season_one_ids: Vec<i64> = seasons[0]["episodes"]
            .as_array()
            .expect("season one episodes")
            .iter()
            .map(|episode| episode["id"].as_i64().expect("episode id"))
            .collect();
        assert_eq!(season_one_ids, vec![13, 14]);
        assert_eq!(body["episodeCount"], 4);
        assert_eq!(body["seasonCount"], 3);
    }

    let (status, body) = app.get("/api/library/10/seasons").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.as_array().expect("seasons array").len(), 3);

    let (status, body) = app.get("/api/library/11").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["seasons"], json!([]));
    assert_eq!(body["seasonNumber"], 2);
    assert_eq!(body["parentTitle"], "Show");
}
