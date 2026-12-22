use super::*;

#[tokio::test]
async fn banner_file_is_preferred_over_generation() {
    if !media_tools_available() {
        return;
    }
    let env = TestEnv::new().await;
    let video = env.root.join("movie.mp4");
    make_video(&video, "320x240");
    env.insert(1, "movie.mp4", false, true, Some(1.0)).await;

    let custom = b"custom-banner-bytes";
    env.file("banner.jpg", custom);

    let response = app(&env.state).oneshot(get("/1/banner")).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get(header::CONTENT_TYPE).unwrap(),
        "image/jpeg"
    );
    assert_eq!(
        response.headers().get(header::CACHE_CONTROL).unwrap(),
        "public, max-age=300, must-revalidate"
    );
    let etag = response
        .headers()
        .get(header::ETAG)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert_eq!(body_bytes(response).await, custom);

    let request = with_header(get("/1/banner"), header::IF_NONE_MATCH, &etag);
    let response = app(&env.state).oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::NOT_MODIFIED);
    assert!(body_bytes(response).await.is_empty());
}

#[tokio::test]
async fn container_serves_poster_and_banner_sidecars() {
    let env = TestEnv::new().await;
    std::fs::create_dir_all(env.root.join("Show")).unwrap();
    env.file("Show/poster.png", b"fake-poster-png");
    env.file("Show/banner.jpg", b"fake-banner-jpeg");
    env.insert(1, "Show", true, true, None).await;

    let poster = app(&env.state).oneshot(get("/1/thumbnail")).await.unwrap();
    assert_eq!(poster.status(), StatusCode::OK);
    assert_eq!(
        poster.headers().get(header::CONTENT_TYPE).unwrap(),
        "image/png"
    );
    assert_eq!(body_bytes(poster).await, b"fake-poster-png".to_vec());

    let banner = app(&env.state).oneshot(get("/1/banner")).await.unwrap();
    assert_eq!(banner.status(), StatusCode::OK);
    assert_eq!(
        banner.headers().get(header::CONTENT_TYPE).unwrap(),
        "image/jpeg"
    );
    assert_eq!(body_bytes(banner).await, b"fake-banner-jpeg".to_vec());
}

#[tokio::test]
async fn explicit_artwork_is_preferred_over_sidecar() {
    let env = TestEnv::new().await;
    std::fs::create_dir_all(env.root.join("Show")).unwrap();
    env.file("Show/poster.png", b"fake-poster-png");
    env.file("Show/custom-poster.webp", b"explicit-poster");
    env.file("Show/custom-banner.png", b"explicit-banner");
    env.insert(1, "Show", true, true, None).await;
    sqlx::query(
        "UPDATE media SET thumbnail_path = 'Show/custom-poster.webp', banner_path = 'Show/custom-banner.png' WHERE id = 1",
    )
    .execute(&env.pool)
    .await
    .unwrap();

    let poster = app(&env.state).oneshot(get("/1/thumbnail")).await.unwrap();
    assert_eq!(poster.status(), StatusCode::OK);
    assert_eq!(
        poster.headers().get(header::CONTENT_TYPE).unwrap(),
        "image/webp"
    );
    assert_eq!(body_bytes(poster).await, b"explicit-poster".to_vec());

    let banner = app(&env.state).oneshot(get("/1/banner")).await.unwrap();
    assert_eq!(banner.status(), StatusCode::OK);
    assert_eq!(
        banner.headers().get(header::CONTENT_TYPE).unwrap(),
        "image/png"
    );
    assert_eq!(body_bytes(banner).await, b"explicit-banner".to_vec());
}

#[tokio::test]
async fn missing_or_empty_explicit_artwork_falls_back_to_sidecar() {
    let env = TestEnv::new().await;
    std::fs::create_dir_all(env.root.join("Show")).unwrap();
    env.file("Show/poster.png", b"sidecar-poster");
    env.file("Show/empty-banner.png", b"");
    env.insert(1, "Show", true, true, None).await;
    sqlx::query(
        "UPDATE media SET thumbnail_path = 'Show/missing.png', banner_path = 'Show/empty-banner.png' WHERE id = 1",
    )
    .execute(&env.pool)
    .await
    .unwrap();
    env.file("Show/banner.jpg", b"sidecar-banner");

    let poster = app(&env.state).oneshot(get("/1/thumbnail")).await.unwrap();
    assert_eq!(poster.status(), StatusCode::OK);
    assert_eq!(body_bytes(poster).await, b"sidecar-poster".to_vec());

    let banner = app(&env.state).oneshot(get("/1/banner")).await.unwrap();
    assert_eq!(banner.status(), StatusCode::OK);
    assert_eq!(body_bytes(banner).await, b"sidecar-banner".to_vec());
}

#[tokio::test]
async fn explicit_artwork_outside_scan_root_is_served() {
    let env = TestEnv::new().await;
    std::fs::create_dir_all(env.root.join("Show")).unwrap();
    let outside = env.dir.join("outside.png");
    std::fs::write(&outside, b"outside").unwrap();
    env.insert(1, "Show", true, true, None).await;
    sqlx::query("UPDATE media SET thumbnail_path = '../outside.png' WHERE id = 1")
        .execute(&env.pool)
        .await
        .unwrap();

    let response = app(&env.state).oneshot(get("/1/thumbnail")).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_bytes(response).await, b"outside".to_vec());
}

#[tokio::test]
async fn container_without_sidecar_uses_first_episode_frame() {
    if !media_tools_available() {
        return;
    }
    let env = TestEnv::new().await;
    std::fs::create_dir_all(env.root.join("Show")).unwrap();
    make_video(&env.root.join("Show/E01.mp4"), "320x240");
    make_video(&env.root.join("Show/E02.mp4"), "320x240");
    env.insert(1, "Show", true, true, None).await;
    env.insert(2, "Show/E01.mp4", false, true, Some(1.0)).await;
    env.insert(3, "Show/E02.mp4", false, true, Some(1.0)).await;
    sqlx::query("UPDATE media SET parent_id = 1, episode_number = 1 WHERE id = 2")
        .execute(&env.pool)
        .await
        .unwrap();
    sqlx::query("UPDATE media SET parent_id = 1, episode_number = 2 WHERE id = 3")
        .execute(&env.pool)
        .await
        .unwrap();

    let thumb = app(&env.state).oneshot(get("/1/thumbnail")).await.unwrap();
    assert_eq!(thumb.status(), StatusCode::OK);
    assert_eq!(
        thumb.headers().get(header::CONTENT_TYPE).unwrap(),
        "image/jpeg"
    );

    let banner = app(&env.state).oneshot(get("/1/banner")).await.unwrap();
    assert_eq!(banner.status(), StatusCode::OK);
}

#[tokio::test]
async fn container_without_direct_episodes_uses_descendant_frame() {
    if !media_tools_available() {
        return;
    }
    let env = TestEnv::new().await;
    std::fs::create_dir_all(env.root.join("tag-other/nested")).unwrap();
    make_video(&env.root.join("tag-other/nested/E01.mp4"), "320x240");
    env.insert(1, "tag-other", true, true, None).await;
    env.insert(2, "tag-other/nested", true, true, None).await;
    env.insert(3, "tag-other/nested/E01.mp4", false, true, Some(1.0))
        .await;
    sqlx::query("UPDATE media SET parent_id = 1 WHERE id = 2")
        .execute(&env.pool)
        .await
        .unwrap();
    sqlx::query("UPDATE media SET parent_id = 2, episode_number = 1 WHERE id = 3")
        .execute(&env.pool)
        .await
        .unwrap();

    let thumb = app(&env.state).oneshot(get("/1/thumbnail")).await.unwrap();
    assert_eq!(thumb.status(), StatusCode::OK);
    assert_eq!(
        thumb.headers().get(header::CONTENT_TYPE).unwrap(),
        "image/jpeg"
    );
}

#[tokio::test]
async fn container_thumbnail_falls_back_when_first_episode_fails() {
    if !media_tools_available() {
        return;
    }
    let env = TestEnv::new().await;
    std::fs::create_dir_all(env.root.join("Show")).unwrap();
    env.file("Show/bad.mp4", b"not a video");
    make_video(&env.root.join("Show/good.mp4"), "320x240");
    env.insert(1, "Show", true, true, None).await;
    env.insert(2, "Show/bad.mp4", false, true, Some(1.0)).await;
    env.insert(3, "Show/good.mp4", false, true, Some(1.0)).await;
    sqlx::query("UPDATE media SET parent_id = 1 WHERE id IN (2, 3)")
        .execute(&env.pool)
        .await
        .unwrap();

    let thumb = app(&env.state).oneshot(get("/1/thumbnail")).await.unwrap();
    assert_eq!(thumb.status(), StatusCode::OK);
    assert_eq!(
        thumb.headers().get(header::CONTENT_TYPE).unwrap(),
        "image/jpeg"
    );
}

#[tokio::test]
async fn missing_media_unsupported_types_and_containers_are_404() {
    let env = TestEnv::new().await;
    env.file("note.txt", b"hello");
    env.insert(1, "note.txt", false, true, None).await;
    env.insert(2, "missing.mp4", false, true, None).await;
    env.insert(3, "show", true, true, None).await;
    env.insert(4, "unavailable.mp4", false, false, None).await;

    for id in [1, 2, 3, 4, 99] {
        for variant in ["thumbnail", "banner"] {
            let response = app(&env.state)
                .oneshot(get(&format!("/{id}/{variant}")))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::NOT_FOUND, "{id}/{variant}");
        }
    }

    let response = app(&env.state)
        .oneshot(get("/abc/thumbnail"))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}
