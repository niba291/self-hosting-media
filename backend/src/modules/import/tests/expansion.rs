use super::*;

#[tokio::test]
async fn expand_children_direct_lists_only_direct_videos() {
    let env = TestEnv::new().await;
    env.file("Collections/Direct/alpha.mp4", b"alpha");
    env.file("Collections/Direct/beta.MKV", b"beta");
    env.file("Collections/Direct/cover.jpg", b"cover");
    env.file("Collections/Direct/Sub/gamma.mp4", b"gamma");
    env.write_json(&json!({
        "version": 1,
        "items": [{
            "path": "Collections/Direct",
            "kind": "video",
            "title": "Direct",
            "isContainer": true,
            "expandChildren": "direct",
            "tags": ["collection", "overwatch"]
        }]
    }));

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["found"], 3);
    assert_eq!(body["created"], 3);
    assert_eq!(body["expanded"], 2);
    assert_eq!(body["warnings"], 0);

    let collection_id = env.media_id("Collections/Direct").await;
    let alpha_id = env.media_id("Collections/Direct/alpha.mp4").await;
    let beta_id = env.media_id("Collections/Direct/beta.MKV").await;
    let alpha_parent: Option<i64> = sqlx::query_scalar("SELECT parent_id FROM media WHERE id = ?")
        .bind(alpha_id)
        .fetch_one(&env.pool)
        .await
        .unwrap();
    let beta_parent: Option<i64> = sqlx::query_scalar("SELECT parent_id FROM media WHERE id = ?")
        .bind(beta_id)
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(alpha_parent, Some(collection_id));
    assert_eq!(beta_parent, Some(collection_id));

    let nested_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media WHERE path = ?")
        .bind("Collections/Direct/Sub/gamma.mp4")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(nested_count, 0);

    let (status, body) = env.get("/api/import/status").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["lastRun"]["found"], 3);
    assert_eq!(body["lastRun"]["expanded"], 2);
}

#[tokio::test]
async fn expand_children_recursive_skips_explicit_nested_containers() {
    let env = TestEnv::new().await;
    env.file("Collections/Recursive/top.mp4", b"top");
    env.file("Collections/Recursive/Sub/deep.webm", b"deep");
    env.file("Collections/Recursive/Keep/nested.mp4", b"nested");
    env.write_json(&json!({
        "version": 1,
        "items": [
            {
                "path": "Collections/Recursive",
                "kind": "video",
                "title": "Recursive",
                "isContainer": true,
                "expandChildren": "recursive"
            },
            {
                "path": "Collections/Recursive/Keep",
                "kind": "video",
                "title": "Keep",
                "isContainer": true,
                "parentPath": "Collections/Recursive"
            }
        ]
    }));

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["found"], 5);
    assert_eq!(body["created"], 5);
    assert_eq!(body["expanded"], 3);
    assert_eq!(body["warnings"], 0);

    env.media_id("Collections/Recursive/top.mp4").await;
    env.media_id("Collections/Recursive/Sub/deep.webm").await;
    let keep_id = env.media_id("Collections/Recursive/Keep").await;
    let nested_id = env.media_id("Collections/Recursive/Keep/nested.mp4").await;
    let nested_parent: Option<i64> = sqlx::query_scalar("SELECT parent_id FROM media WHERE id = ?")
        .bind(nested_id)
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(nested_parent, Some(keep_id));
}

#[tokio::test]
async fn expanded_children_inherit_tags_and_build_title() {
    let env = TestEnv::new().await;
    env.file("Collections/Inherited/My_Clip.Name.mp4", b"clip");
    env.write_json(&json!({
        "version": 1,
        "items": [{
            "path": "Collections/Inherited",
            "kind": "short",
            "title": "Inherited",
            "isContainer": true,
            "expandChildren": "direct",
            "tags": ["Alpha", "beta"]
        }]
    }));

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let child_id = env.media_id("Collections/Inherited/My_Clip.Name.mp4").await;
    let parent_id = env.media_id("Collections/Inherited").await;

    type ChildRow = (
        String,
        Option<i64>,
        i64,
        Option<i64>,
        Option<i64>,
        Option<i64>,
        Option<f64>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
    );

    let (
        title,
        parent,
        is_container,
        season,
        episode,
        year,
        duration,
        description,
        rating_url,
        thumbnail_path,
        banner_path,
    ): ChildRow = sqlx::query_as(
        "SELECT title, parent_id, is_container, season_number, episode_number, year, \
         duration_secs, description, rating_url, thumbnail_path, banner_path \
         FROM media WHERE id = ?",
    )
    .bind(child_id)
    .fetch_one(&env.pool)
    .await
    .unwrap();

    assert_eq!(title, "My Clip Name");
    assert_eq!(parent, Some(parent_id));
    assert_eq!(is_container, 0);
    assert_eq!(season, None);
    assert_eq!(episode, None);
    assert_eq!(year, None);
    assert_eq!(duration, None);
    assert_eq!(description, None);
    assert_eq!(rating_url, None);
    assert_eq!(thumbnail_path, None);
    assert_eq!(banner_path, None);
    assert_eq!(
        env.tags_of(child_id).await,
        vec!["Alpha".to_string(), "beta".to_string()]
    );
}

#[tokio::test]
async fn explicit_item_wins_over_expanded_file() {
    let env = TestEnv::new().await;
    env.file("Collections/Explicit/alpha.mp4", b"alpha");
    env.file("Collections/Explicit/beta.mp4", b"beta");
    env.write_json(&json!({
        "version": 1,
        "items": [
            {
                "path": "Collections/Explicit",
                "kind": "video",
                "title": "Explicit",
                "isContainer": true,
                "expandChildren": "recursive",
                "tags": ["root"]
            },
            {
                "path": "Collections/Explicit/alpha.mp4",
                "kind": "short",
                "title": "Custom Alpha",
                "parentPath": "Collections/Explicit",
                "tags": ["custom"]
            }
        ]
    }));

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["found"], 3);
    assert_eq!(body["created"], 3);
    assert_eq!(body["expanded"], 1);

    let alpha_id = env.media_id("Collections/Explicit/alpha.mp4").await;
    let beta_id = env.media_id("Collections/Explicit/beta.mp4").await;
    let alpha_title: String = sqlx::query_scalar("SELECT title FROM media WHERE id = ?")
        .bind(alpha_id)
        .fetch_one(&env.pool)
        .await
        .unwrap();
    let beta_title: String = sqlx::query_scalar("SELECT title FROM media WHERE id = ?")
        .bind(beta_id)
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(alpha_title, "Custom Alpha");
    assert_eq!(env.tags_of(alpha_id).await, vec!["custom".to_string()]);
    assert_eq!(beta_title, "beta");
    assert_eq!(env.tags_of(beta_id).await, vec!["root".to_string()]);
}

#[tokio::test]
async fn expansion_ignores_hidden_and_temporary_entries() {
    let env = TestEnv::new().await;
    env.file("Collections/Ignored/ok.mp4", b"ok");
    env.file("Collections/Ignored/OTHER.MOV", b"other");
    env.file("Collections/Ignored/.hidden.mp4", b"hidden");
    env.file("Collections/Ignored/@eaDir/inside.mp4", b"inside");
    env.file("Collections/Ignored/#recycle/inside.mp4", b"inside");
    env.file("Collections/Ignored/.hidden-dir/inside.mp4", b"inside");
    env.file("Collections/Ignored/broken.part", b"part");
    env.file("Collections/Ignored/broken.tmp", b"tmp");
    env.file("Collections/Ignored/broken.!qb", b"qb");
    env.file("Collections/Ignored/image.jpg", b"image");
    env.write_json(&json!({
        "version": 1,
        "items": [{
            "path": "Collections/Ignored",
            "kind": "video",
            "title": "Ignored",
            "isContainer": true,
            "expandChildren": "recursive"
        }]
    }));

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["found"], 3);
    assert_eq!(body["expanded"], 2);

    env.media_id("Collections/Ignored/ok.mp4").await;
    env.media_id("Collections/Ignored/OTHER.MOV").await;
    for ignored in [
        "Collections/Ignored/.hidden.mp4",
        "Collections/Ignored/@eaDir/inside.mp4",
        "Collections/Ignored/#recycle/inside.mp4",
        "Collections/Ignored/.hidden-dir/inside.mp4",
        "Collections/Ignored/broken.part",
        "Collections/Ignored/broken.tmp",
        "Collections/Ignored/broken.!qb",
        "Collections/Ignored/image.jpg",
    ] {
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media WHERE path = ?")
            .bind(ignored)
            .fetch_one(&env.pool)
            .await
            .unwrap();
        assert_eq!(count, 0, "{ignored}");
    }
}

#[tokio::test]
async fn invalid_expand_children_leaves_database_untouched() {
    let env = TestEnv::new().await;
    env.file("Collections/Valid/clip.mp4", b"clip");
    env.write_json(&json!({
        "version": 1,
        "items": [{
            "path": "Collections/Valid",
            "kind": "video",
            "title": "Valid",
            "isContainer": true,
            "expandChildren": "direct"
        }]
    }));
    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let media_before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    let runs_before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM import_runs")
        .fetch_one(&env.pool)
        .await
        .unwrap();

    for bad in [
        json!({
            "version": 1,
            "items": [{
                "path": "Collections/Valid",
                "kind": "video",
                "title": "No Container",
                "expandChildren": "direct"
            }]
        }),
        json!({
            "version": 1,
            "items": [{
                "path": "Collections/Valid",
                "kind": "video",
                "title": "Wrong Value",
                "isContainer": true,
                "expandChildren": "all"
            }]
        }),
    ] {
        env.write_json(&bad);
        let (status, body) = env.post("/api/import").await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{bad}");
        assert_eq!(body["error"], "bad_request");
    }

    let media_after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    let runs_after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM import_runs")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(media_after, media_before);
    assert_eq!(runs_after, runs_before);
}

#[tokio::test]
async fn missing_expanded_container_reports_only_container_warning() {
    let env = TestEnv::new().await;
    env.write_json(&json!({
        "version": 1,
        "items": [{
            "path": "Collections/Missing",
            "kind": "video",
            "title": "Missing",
            "isContainer": true,
            "expandChildren": "direct"
        }]
    }));

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["found"], 1);
    assert_eq!(body["expanded"], 0);
    assert_eq!(body["warnings"], 1);

    let id = env.media_id("Collections/Missing").await;
    let available: i64 = sqlx::query_scalar("SELECT available FROM media WHERE id = ?")
        .bind(id)
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(available, 0);
}

#[tokio::test]
async fn second_import_preserves_expanded_child_ids_and_watch_state() {
    let env = TestEnv::new().await;
    env.file("Collections/Watch/clip.mp4", b"clip");
    env.write_json(&json!({
        "version": 1,
        "items": [{
            "path": "Collections/Watch",
            "kind": "video",
            "title": "Watch",
            "isContainer": true,
            "expandChildren": "direct"
        }]
    }));

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["expanded"], 1);
    let child_id = env.media_id("Collections/Watch/clip.mp4").await;

    let (status, body) = env
        .request(
            Method::PUT,
            &format!("/api/media/{child_id}/watch-state"),
            Some(json!({ "positionSecs": 10.0, "durationSecs": 100.0 })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["found"], 2);
    assert_eq!(body["created"], 0);
    assert_eq!(body["updated"], 2);
    assert_eq!(body["expanded"], 1);

    let same_id = env.media_id("Collections/Watch/clip.mp4").await;
    assert_eq!(same_id, child_id);
    let (status, body) = env.get(&format!("/api/media/{child_id}")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["watchState"]["positionSecs"], 10.0);
    assert_eq!(body["watchState"]["status"], "watching");
}

#[cfg(unix)]
#[tokio::test]
async fn expansion_follows_symlinked_container_outside_library_base() {
    use std::os::unix::fs::symlink;

    let env = TestEnv::new().await;
    let real_dir = env.dir.join("real-kiriko");
    std::fs::create_dir_all(&real_dir).unwrap();
    std::fs::write(real_dir.join("clip.mp4"), b"clip").unwrap();
    symlink(&real_dir, env.root.join("folders-link")).unwrap();
    env.write_json(&json!({
        "version": 1,
        "items": [{
            "path": "folders-link",
            "kind": "video",
            "title": "Kiriko",
            "isContainer": true,
            "expandChildren": "direct"
        }]
    }));

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["found"], 2);
    assert_eq!(body["expanded"], 1);
    assert_eq!(body["warnings"], 0);

    let child_id = env.media_id("folders-link/clip.mp4").await;
    let available: i64 = sqlx::query_scalar("SELECT available FROM media WHERE id = ?")
        .bind(child_id)
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(available, 1);
}

#[cfg(unix)]
#[tokio::test]
async fn expansion_includes_symlinked_files_and_dirs_outside_library_base() {
    use std::os::unix::fs::symlink;

    let env = TestEnv::new().await;
    let pool_dir = env.dir.join("pool");
    std::fs::create_dir_all(&pool_dir).unwrap();
    std::fs::write(pool_dir.join("real.mp4"), b"real").unwrap();
    let sub_dir = env.dir.join("pool-sub");
    std::fs::create_dir_all(&sub_dir).unwrap();
    std::fs::write(sub_dir.join("deep.mp4"), b"deep").unwrap();

    env.dir("Collections/Linked");
    symlink(
        pool_dir.join("real.mp4"),
        env.root.join("Collections/Linked/linked.mp4"),
    )
    .unwrap();
    symlink(
        env.dir.join("pool/missing.mp4"),
        env.root.join("Collections/Linked/broken.mp4"),
    )
    .unwrap();
    symlink(&sub_dir, env.root.join("Collections/Linked/sub")).unwrap();

    env.write_json(&json!({
        "version": 1,
        "items": [{
            "path": "Collections/Linked",
            "kind": "video",
            "title": "Linked",
            "isContainer": true,
            "expandChildren": "recursive"
        }]
    }));

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["found"], 3);
    assert_eq!(body["created"], 3);
    assert_eq!(body["expanded"], 2);
    assert_eq!(body["warnings"], 0);

    for path in [
        "Collections/Linked/linked.mp4",
        "Collections/Linked/sub/deep.mp4",
    ] {
        let id = env.media_id(path).await;
        let available: i64 = sqlx::query_scalar("SELECT available FROM media WHERE id = ?")
            .bind(id)
            .fetch_one(&env.pool)
            .await
            .unwrap();
        assert_eq!(available, 1, "{path}");
    }

    let broken_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media WHERE path = ?")
        .bind("Collections/Linked/broken.mp4")
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(broken_count, 0);
}

#[tokio::test]
async fn expansion_uses_absolute_container_path_as_is() {
    let env = TestEnv::new().await;
    let outside_dir = env.dir.join("srv-data/folders/game-h");
    std::fs::create_dir_all(&outside_dir).unwrap();
    std::fs::write(outside_dir.join("clip.mp4"), b"clip").unwrap();
    let container_path = outside_dir.to_string_lossy().replace('\\', "/");
    env.write_json(&json!({
        "version": 1,
        "items": [{
            "path": container_path.clone(),
            "kind": "video",
            "title": "game-h",
            "isContainer": true,
            "expandChildren": "direct"
        }]
    }));

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["found"], 2);
    assert_eq!(body["expanded"], 1);
    assert_eq!(body["warnings"], 0);

    let child_path = format!("{container_path}/clip.mp4");
    let child_id = env.media_id(&child_path).await;
    let available: i64 = sqlx::query_scalar("SELECT available FROM media WHERE id = ?")
        .bind(child_id)
        .fetch_one(&env.pool)
        .await
        .unwrap();
    assert_eq!(available, 1);
}

#[tokio::test]
async fn containers_expand_recursively_without_expand_children() {
    let env = TestEnv::new().await;
    env.file("folders/game-h/top.mp4", b"top");
    env.file("folders/game-h/sub/deep.mp4", b"deep");
    env.file("Series/Show/episode.mkv", b"episode");
    env.write_json(&json!({
        "version": 1,
        "items": [
            {
                "path": "folders/game-h",
                "kind": "video",
                "title": "game-h",
                "isContainer": true
            },
            {
                "path": "Series/Show",
                "kind": "series",
                "title": "Show",
                "isContainer": true
            }
        ]
    }));

    let (status, body) = env.post("/api/import").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["found"], 5);
    assert_eq!(body["created"], 5);
    assert_eq!(body["expanded"], 3);
    assert_eq!(body["warnings"], 0);

    env.media_id("folders/game-h/top.mp4").await;
    env.media_id("folders/game-h/sub/deep.mp4").await;
    env.media_id("Series/Show/episode.mkv").await;
}
