use super::*;

#[tokio::test]
async fn patch_metadata_updates_description_and_adds_tags() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(10, "series", "Show").container()).await;
    insert_media(
        &app.pool,
        Seed::new(11, "movie", "Clip").child_without_number(10),
    )
    .await;
    insert_tag(&app.pool, 1, "existing").await;
    attach_tag(&app.pool, 10, 1).await;

    let (status, body) = app
        .patch(
            "/api/media/10",
            json!({
                "description": "  Sinopsis de la colección  ",
                "tags": ["tag-main", "tag-1", "tag-main", "  tag-2  "]
            }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["id"], 10);
    assert_eq!(body["description"], "Sinopsis de la colección");
    assert_eq!(
        body["tags"],
        json!(["existing", "tag-1", "tag-2", "tag-main"])
    );

    let (status, body) = app.get("/api/media/10").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["description"], "Sinopsis de la colección");
    assert_eq!(
        body["tags"],
        json!(["existing", "tag-1", "tag-2", "tag-main"])
    );

    let (status, body) = app
        .patch("/api/media/11", json!({ "tags": ["tag-2", "short"] }))
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["description"], Value::Null);
    assert_eq!(body["tags"], json!(["short", "tag-2"]));

    let (status, body) = app.get("/api/media/11").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["description"], Value::Null);
    assert_eq!(body["tags"], json!(["short", "tag-2"]));

    let (status, body) = app.get("/api/tags").await;
    assert_eq!(status, StatusCode::OK);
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
        vec![
            ("tag-2", 2),
            ("existing", 1),
            ("short", 1),
            ("tag-1", 1),
            ("tag-main", 1)
        ]
    );

    let (status, body) = app.get("/api/media?tag=tag-1").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(titles(&body), vec!["Show"]);
}

#[tokio::test]
async fn patch_metadata_upserts_tags_case_insensitively_and_marks_manual() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;
    insert_tag(&app.pool, 1, "tag-1").await;
    attach_tag(&app.pool, 1, 1).await;

    let (status, body) = app
        .patch("/api/media/1", json!({ "tags": ["tag-1", "new"] }))
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["tags"], json!(["new", "tag-1"]));

    let sources: Vec<(String, String)> = sqlx::query_as(
        "SELECT t.name, mt.source FROM media_tags mt JOIN tags t ON t.id = mt.tag_id \
         WHERE mt.media_id = ? ORDER BY t.name",
    )
    .bind(1)
    .fetch_all(&app.pool)
    .await
    .unwrap();
    assert_eq!(
        sources,
        vec![
            ("new".to_string(), "manual".to_string()),
            ("tag-1".to_string(), "manual".to_string())
        ]
    );
    let tag_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM tags")
        .fetch_one(&app.pool)
        .await
        .unwrap();
    assert_eq!(tag_count, 2);
}

#[tokio::test]
async fn patch_metadata_clears_description_and_keeps_empty_patch_as_noop() {
    let app = TestApp::new().await;
    insert_media(
        &app.pool,
        Seed::new(1, "movie", "Movie").description("old synopsis"),
    )
    .await;
    insert_tag(&app.pool, 1, "existing").await;
    attach_tag(&app.pool, 1, 1).await;

    let (status, body) = app.patch("/api/media/1", json!({})).await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["description"], "old synopsis");
    assert_eq!(body["tags"], json!(["existing"]));

    let (status, body) = app
        .patch("/api/media/1", json!({ "description": null }))
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["description"], Value::Null);
    assert_eq!(body["tags"], json!(["existing"]));

    let (status, body) = app
        .patch("/api/media/1", json!({ "description": "new synopsis" }))
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["description"], "new synopsis");

    let (status, body) = app
        .patch("/api/media/1", json!({ "description": "   " }))
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["description"], Value::Null);
}

#[tokio::test]
async fn patch_metadata_sets_and_clears_links() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;

    let (status, body) = app
        .patch(
            "/api/media/1",
            json!({
                "links": [
                    "  https://example.com/movie  ",
                    "http://example.com/trailer",
                    "https://example.com/movie"
                ]
            }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(
        body["links"],
        json!(["https://example.com/movie", "http://example.com/trailer"])
    );

    let (status, body) = app.get("/api/media/1").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body["links"],
        json!(["https://example.com/movie", "http://example.com/trailer"])
    );

    let (status, body) = app
        .patch("/api/media/1", json!({ "tags": ["later"] }))
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(
        body["links"],
        json!(["https://example.com/movie", "http://example.com/trailer"])
    );

    let (status, body) = app.patch("/api/media/1", json!({ "links": [] })).await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["links"], json!([]));
}

#[tokio::test]
async fn patch_metadata_rejects_invalid_bodies_missing_media_and_bad_ids() {
    let app = TestApp::new().await;
    insert_media(&app.pool, Seed::new(1, "movie", "Movie")).await;

    let (status, body) = app
        .patch("/api/library/1", json!({ "description": "desde library" }))
        .await;
    assert_eq!(status, StatusCode::OK, "body {body}");
    assert_eq!(body["description"], "desde library");

    let (status, body) = app
        .patch("/api/media/1", json!(["not", "an", "object"]))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"], "bad_request");

    for payload in [
        json!({ "description": 123 }),
        json!({ "description": true }),
        json!({ "description": ["x"] }),
        json!({ "tags": "tag-1" }),
        json!({ "tags": 123 }),
        json!({ "tags": null }),
        json!({ "tags": ["ok", 5] }),
        json!({ "tags": [""] }),
        json!({ "tags": ["   "] }),
        json!({ "links": "https://example.com" }),
        json!({ "links": null }),
        json!({ "links": [5] }),
        json!({ "links": [""] }),
        json!({ "links": ["javascript:alert(1)"] }),
        json!({ "links": ["ftp://example.com/file"] }),
        json!({ "links": ["https://"] }),
        json!({ "links": ["https://example.com/a b"] }),
        json!({ "title": "Changed" }),
        json!({ "unknown": true }),
    ] {
        let (status, body) = app.patch("/api/media/1", payload.clone()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "payload {payload}");
        assert_eq!(body["error"], "bad_request", "payload {payload}");
    }

    let (status, body) = app.patch("/api/media/abc", json!({})).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"], "bad_request");

    let (status, body) = app.patch("/api/media/999", json!({})).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "not_found");

    let (status, body) = app.patch("/api/library/999", json!({})).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "not_found");

    let (status, body) = app.get("/api/media/1").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["description"], "desde library");
    assert_eq!(body["links"], json!([]));
    assert_eq!(body["tags"], json!([]));
}
