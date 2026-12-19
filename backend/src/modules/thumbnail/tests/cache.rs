use super::*;

#[tokio::test]
async fn generation_failure_is_cached_and_returns_503() {
    if !media_tools_available() {
        return;
    }
    let env = TestEnv::new().await;
    env.file("broken.mp4", b"this is not a video");
    env.insert(1, "broken.mp4", false, true, None).await;

    let first = app(&env.state).oneshot(get("/1/thumbnail")).await.unwrap();
    assert_eq!(first.status(), StatusCode::SERVICE_UNAVAILABLE);
    let first_body = body_bytes(first).await;
    let first_json: serde_json::Value = serde_json::from_slice(&first_body).unwrap();
    assert_eq!(first_json["error"], "service_unavailable");

    let markers: Vec<PathBuf> = env
        .cache_files()
        .into_iter()
        .filter(|path| path.extension().is_some_and(|ext| ext == "fail"))
        .collect();
    assert_eq!(markers.len(), 1);
    let marker_message = std::fs::read_to_string(&markers[0]).unwrap();

    let second = app(&env.state).oneshot(get("/1/thumbnail")).await.unwrap();
    assert_eq!(second.status(), StatusCode::SERVICE_UNAVAILABLE);
    let second_body = body_bytes(second).await;
    let second_json: serde_json::Value = serde_json::from_slice(&second_body).unwrap();
    assert_eq!(second_json["error"], "service_unavailable");
    assert_eq!(second_json["message"], marker_message);
}

#[tokio::test]
async fn concurrent_requests_share_a_single_cache_entry() {
    if !media_tools_available() {
        return;
    }
    let env = TestEnv::new().await;
    let video = env.root.join("movie.mp4");
    make_video(&video, "320x240");
    env.insert(1, "movie.mp4", false, true, Some(1.0)).await;

    let first = app(&env.state).oneshot(get("/1/thumbnail"));
    let second = app(&env.state).oneshot(get("/1/thumbnail"));
    let (first, second) = tokio::join!(first, second);

    assert_eq!(first.unwrap().status(), StatusCode::OK);
    assert_eq!(second.unwrap().status(), StatusCode::OK);
    let jpegs: Vec<PathBuf> = env
        .cache_files()
        .into_iter()
        .filter(|path| path.extension().is_some_and(|ext| ext == "jpg"))
        .collect();
    assert_eq!(jpegs.len(), 1);
}
