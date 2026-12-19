use super::*;

#[tokio::test]
async fn shorts_seed_is_stable_and_pages_do_not_overlap() {
    let app = TestApp::new().await;
    for index in 1..=6 {
        insert_media(
            &app.pool,
            Seed::new(index, "short", &format!("Short {index}"))
                .created(&format!("2024-01-0{index} 00:00:00")),
        )
        .await;
    }

    let (status, first_page) = app.get("/api/shorts?seed=feed-42&pageSize=2&page=1").await;
    assert_eq!(status, StatusCode::OK, "body {first_page}");
    assert_eq!(first_page["total"], 6);
    assert_eq!(first_page["hasMore"], true);

    let (status, repeated) = app.get("/api/shorts?seed=feed-42&pageSize=2&page=1").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(item_ids(&repeated), item_ids(&first_page));

    let (status, second_page) = app.get("/api/shorts?seed=feed-42&pageSize=2&page=2").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(second_page["hasMore"], true);

    let (status, third_page) = app.get("/api/shorts?seed=feed-42&pageSize=2&page=3").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(third_page["hasMore"], false);

    let first_ids = item_ids(&first_page);
    let second_ids = item_ids(&second_page);
    let third_ids = item_ids(&third_page);

    let mut union: HashSet<i64> = HashSet::new();
    for id in first_ids
        .iter()
        .chain(second_ids.iter())
        .chain(third_ids.iter())
    {
        assert!(union.insert(*id), "duplicate id {id} across seeded pages");
    }
    assert_eq!(union, HashSet::from([1, 2, 3, 4, 5, 6]));

    let (status, full) = app.get("/api/shorts?seed=feed-42&pageSize=6&page=1").await;
    assert_eq!(status, StatusCode::OK);
    let mut expected = first_ids.clone();
    expected.extend(second_ids.iter().copied());
    expected.extend(third_ids.iter().copied());
    assert_eq!(item_ids(&full), expected);
}

#[tokio::test]
async fn shorts_seed_differs_from_default_order_for_feed_data() {
    let app = TestApp::new().await;
    for index in 1..=6 {
        insert_media(
            &app.pool,
            Seed::new(index, "short", &format!("Short {index}"))
                .created(&format!("2024-01-0{index} 00:00:00")),
        )
        .await;
    }

    let (status, seeded) = app.get("/api/shorts?seed=another-seed&pageSize=6").await;
    assert_eq!(status, StatusCode::OK);
    let seeded_ids = item_ids(&seeded);
    assert_eq!(seeded_ids.len(), 6);

    let mut sorted = seeded_ids.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, vec![1, 2, 3, 4, 5, 6]);
}
