use super::*;

#[tokio::test]
async fn scan_root_generates_catalog_hierarchy() {
    let scan_root = std::env::temp_dir().join(format!(
        "selfhost-scan-root-{}-{}",
        std::process::id(),
        NEXT_DIR.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(scan_root.join("collection-misc/sub")).unwrap();
    std::fs::write(scan_root.join("collection-misc/clip.mp4"), b"clip").unwrap();
    std::fs::write(scan_root.join("collection-misc/sub/deep.mp4"), b"deep").unwrap();
    std::fs::create_dir_all(scan_root.join("tag-main/tag-1")).unwrap();
    std::fs::write(scan_root.join("tag-main/tag-1/clip.mp4"), b"clip").unwrap();

    let env = TestEnv::with_scan_root(scan_root.clone()).await;
    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["found"], 7);
    assert_eq!(body["expanded"], 3);
    assert_eq!(body["warnings"], 0);

    let root_text = scan_root.to_string_lossy().replace('\\', "/");
    let child_id = env
        .media_id(&format!("{root_text}/collection-misc/clip.mp4"))
        .await;
    let available: i64 = sqlx::query_scalar("SELECT available FROM media WHERE id = ?")
        .bind(child_id)
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(available, 1);
    let deep_id = env
        .media_id(&format!("{root_text}/collection-misc/sub/deep.mp4"))
        .await;
    let parent_id = env
        .media_id(&format!("{root_text}/collection-misc/sub"))
        .await;
    let deep_parent: Option<i64> = sqlx::query_scalar("SELECT parent_id FROM media WHERE id = ?")
        .bind(deep_id)
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(deep_parent, Some(parent_id));

    std::fs::remove_dir_all(&scan_root).unwrap();
}
