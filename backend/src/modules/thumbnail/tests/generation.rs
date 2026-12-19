use super::*;

#[test]
fn width_validation_accepts_documented_range() {
    assert_eq!(parse_width(None, 320).unwrap(), 320);
    assert_eq!(parse_width(Some("64"), 320).unwrap(), 64);
    assert_eq!(parse_width(Some("1024"), 320).unwrap(), 1024);
    assert!(parse_width(Some("63"), 320).is_err());
    assert!(parse_width(Some("1025"), 320).is_err());
    assert!(parse_width(Some("abc"), 320).is_err());
    assert!(parse_width(Some(""), 320).is_err());
}

#[test]
fn if_none_match_accepts_lists_weak_tags_and_star() {
    assert!(crate::modules::thumbnail::if_none_match_matches(
        "\"abc\"", "\"abc\""
    ));
    assert!(crate::modules::thumbnail::if_none_match_matches(
        "W/\"abc\"",
        "\"abc\""
    ));
    assert!(crate::modules::thumbnail::if_none_match_matches(
        "\"other\", \"abc\"",
        "\"abc\""
    ));
    assert!(crate::modules::thumbnail::if_none_match_matches(
        "*", "\"abc\""
    ));
    assert!(!crate::modules::thumbnail::if_none_match_matches(
        "\"other\"",
        "\"abc\""
    ));
}

#[test]
fn variants_have_distinct_names() {
    assert_ne!(Variant::Thumbnail.as_str(), Variant::Banner.as_str());
}

#[tokio::test]
async fn thumbnail_returns_jpeg_and_honours_if_none_match() {
    if !media_tools_available() {
        return;
    }
    let env = TestEnv::new().await;
    let video = env.root.join("movie.mp4");
    make_video(&video, "320x240");
    env.insert(1, "movie.mp4", false, true, Some(1.0)).await;

    let response = app(&env.state).oneshot(get("/1/thumbnail")).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get(header::CONTENT_TYPE).unwrap(),
        "image/jpeg"
    );
    assert_eq!(
        response.headers().get(header::CACHE_CONTROL).unwrap(),
        "public, max-age=300, must-revalidate"
    );
    assert_eq!(
        response
            .headers()
            .get(header::X_CONTENT_TYPE_OPTIONS)
            .unwrap(),
        "nosniff"
    );
    let etag = response
        .headers()
        .get(header::ETAG)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    let length = response
        .headers()
        .get(header::CONTENT_LENGTH)
        .unwrap()
        .to_str()
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let body = body_bytes(response).await;
    assert_eq!(body.len(), length);
    assert!(body.starts_with(&[0xFF, 0xD8]), "expected a JPEG body");
    assert_eq!(image_size(&cache_jpeg(&env)).0, 320);

    for value in [
        etag.clone(),
        format!("W/{etag}"),
        format!("\"other\", {etag}"),
        "*".to_string(),
    ] {
        let request = with_header(get("/1/thumbnail"), header::IF_NONE_MATCH, &value);
        let response = app(&env.state).oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_MODIFIED, "{value}");
        assert_eq!(
            response
                .headers()
                .get(header::ETAG)
                .unwrap()
                .to_str()
                .unwrap(),
            etag
        );
        assert!(body_bytes(response).await.is_empty());
    }
}

#[tokio::test]
async fn width_query_changes_cache_key_without_upscaling() {
    if !media_tools_available() {
        return;
    }
    let env = TestEnv::new().await;
    let video = env.root.join("movie.mp4");
    make_video(&video, "320x240");
    env.insert(1, "movie.mp4", false, true, Some(1.0)).await;

    let tiny_video = env.root.join("tiny.mp4");
    make_video(&tiny_video, "32x24");
    env.insert(2, "tiny.mp4", false, true, Some(1.0)).await;

    let default = app(&env.state).oneshot(get("/1/thumbnail")).await.unwrap();
    let default_etag = default
        .headers()
        .get(header::ETAG)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert_eq!(default.status(), StatusCode::OK);
    assert_eq!(image_size(&cache_jpeg(&env)).0, 320);
    let before = cache_jpegs(&env);

    let small = app(&env.state)
        .oneshot(get("/1/thumbnail?w=64"))
        .await
        .unwrap();
    assert_eq!(small.status(), StatusCode::OK);
    let small_etag = small
        .headers()
        .get(header::ETAG)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert_ne!(default_etag, small_etag);

    let small_cache: Vec<PathBuf> = cache_jpegs(&env)
        .into_iter()
        .filter(|path| !before.contains(path))
        .collect();
    assert_eq!(small_cache.len(), 1);
    assert_eq!(image_size(&small_cache[0]).0, 64);

    let before_tiny = cache_jpegs(&env);
    let upscaled = app(&env.state).oneshot(get("/2/thumbnail")).await.unwrap();
    assert_eq!(upscaled.status(), StatusCode::OK);
    let tiny_cache: Vec<PathBuf> = cache_jpegs(&env)
        .into_iter()
        .filter(|path| !before_tiny.contains(path))
        .collect();
    assert_eq!(tiny_cache.len(), 1);
    assert_eq!(image_size(&tiny_cache[0]), (32, 24));

    for value in ["63", "1025", "abc"] {
        let response = app(&env.state)
            .oneshot(get(&format!("/1/thumbnail?w={value}")))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "w={value}");
    }
}

#[tokio::test]
async fn banner_is_16_9_and_ignores_width() {
    if !media_tools_available() {
        return;
    }
    let env = TestEnv::new().await;
    let video = env.root.join("movie.mp4");
    make_video(&video, "320x240");
    env.insert(1, "movie.mp4", false, true, Some(1.0)).await;

    let response = app(&env.state).oneshot(get("/1/banner")).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get(header::CONTENT_TYPE).unwrap(),
        "image/jpeg"
    );
    assert!(body_bytes(response).await.starts_with(&[0xFF, 0xD8]));
    assert_eq!(image_size(&cache_jpeg(&env)), (1280, 720));

    let ignored = app(&env.state)
        .oneshot(get("/1/banner?w=not-a-number"))
        .await
        .unwrap();
    assert_eq!(ignored.status(), StatusCode::OK);
}
