use serde_json::json;

use crate::core::error::AppError;

use super::*;

fn parse(value: serde_json::Value) -> Result<LibraryDocument, AppError> {
    parse_library(value.to_string().as_bytes())
}

#[test]
fn parses_minimal_document_with_defaults() {
    let document = parse(json!({
        "version": 1,
        "items": [{
            "path": "Movies/Dune.mkv",
            "kind": "movie",
            "title": "  Dune  "
        }]
    }))
    .expect("minimal document should parse");

    assert_eq!(document.items.len(), 1);
    let item = &document.items[0];
    assert_eq!(item.title, "Dune");
    assert!(!item.is_container);
    assert!(item.tags.is_empty());
    assert_eq!(item.parent_path, None);
    assert_eq!(item.poster_path, None);
}

#[test]
fn parses_full_item_and_normalizes_tags() {
    let document = parse(json!({
        "version": 1,
        "items": [{
            "path": "folders/overwatch/kiriko",
            "kind": "video",
            "title": "Kiriko",
            "isContainer": true,
            "tags": [" Overwatch ", "kiriko", "OVERWATCH", ""],
            "posterPath": "folders/overwatch/kiriko/poster.jpg",
            "bannerPath": "folders/overwatch/kiriko/banner.jpg",
            "ratingUrl": "https://example.com/1",
            "year": 2024,
            "durationSecs": 12.5,
            "description": "desc",
            "addedAt": "2026-12-15T10:00:00Z"
        }]
    }))
    .expect("full item should parse");

    let item = &document.items[0];
    assert_eq!(item.tags, vec!["Overwatch", "kiriko"]);
    assert_eq!(
        item.poster_path.as_deref(),
        Some("folders/overwatch/kiriko/poster.jpg")
    );
    assert_eq!(item.year, Some(2024));
    assert_eq!(item.duration_secs, Some(12.5));
    assert_eq!(item.added_at.as_deref(), Some("2026-12-15T10:00:00Z"));
}

#[test]
fn rejects_wrong_version_and_missing_sections() {
    assert!(parse(json!({ "version": 2, "items": [] })).is_err());
    assert!(parse(json!({ "items": [] })).is_err());
    assert!(parse(json!({ "version": 1 })).is_err());
    assert!(parse(json!({ "version": 1, "items": "nope" })).is_err());
}

#[test]
fn rejects_duplicate_and_unsafe_paths() {
    for value in [
        json!({
            "version": 1,
            "items": [
                { "path": "a.mp4", "kind": "movie", "title": "A" },
                { "path": "a.mp4", "kind": "movie", "title": "B" }
            ]
        }),
        json!({
            "version": 1,
            "items": [{ "path": "/srv/../abs.mp4", "kind": "movie", "title": "A" }]
        }),
        json!({
            "version": 1,
            "items": [{ "path": "a/../b.mp4", "kind": "movie", "title": "A" }]
        }),
        json!({
            "version": 1,
            "items": [{ "path": "./a.mp4", "kind": "movie", "title": "A" }]
        }),
        json!({
            "version": 1,
            "items": [{ "path": "a//b.mp4", "kind": "movie", "title": "A" }]
        }),
        json!({
            "version": 1,
            "items": [{ "path": "a\\b.mp4", "kind": "movie", "title": "A" }]
        }),
    ] {
        assert!(parse(value).is_err());
    }
}

#[test]
fn accepts_absolute_paths() {
    let document = parse(json!({
        "version": 1,
        "items": [
            { "path": "/srv/data/folders", "kind": "video", "title": "Folders", "isContainer": true },
            { "path": "/srv/data/folders/a.mp4", "parentPath": "/srv/data/folders", "kind": "video", "title": "A" }
        ]
    }))
    .expect("absolute paths should parse");
    assert_eq!(document.items.len(), 2);
    assert_eq!(document.items[0].path, "/srv/data/folders");
    assert_eq!(
        document.items[1].parent_path.as_deref(),
        Some("/srv/data/folders")
    );
}

#[test]
fn rejects_invalid_fields() {
    for value in [
        json!({
            "version": 1,
            "items": [{ "path": "a.mp4", "kind": "movie", "title": "  " }]
        }),
        json!({
            "version": 1,
            "items": [{ "path": "a.mp4", "kind": "movie", "title": "A", "tags": "x" }]
        }),
        json!({
            "version": 1,
            "items": [{ "path": "a.mp4", "kind": "movie", "title": "A", "posterPath": 3 }]
        }),
        json!({
            "version": 1,
            "items": [{ "path": "a.mp4", "kind": "movie", "title": "A", "ratingUrl": "ftp://x" }]
        }),
        json!({
            "version": 1,
            "items": [{ "path": "a.mp4", "kind": "movie", "title": "A", "seasonNumber": -1 }]
        }),
        json!({
            "version": 1,
            "items": [{ "path": "a.mp4", "kind": "movie", "title": "A", "episodeNumber": -1 }]
        }),
        json!({
            "version": 1,
            "items": [{ "path": "a.mp4", "kind": "movie", "title": "A", "year": 1700 }]
        }),
        json!({
            "version": 1,
            "items": [{ "path": "a.mp4", "kind": "movie", "title": "A", "durationSecs": -1 }]
        }),
        json!({
            "version": 1,
            "items": [{ "path": "a.mp4", "kind": "movie", "title": "A", "addedAt": "yesterday" }]
        }),
        json!({
            "version": 1,
            "items": [{ "path": "a.mp4", "kind": "movie", "title": "A", "posterPath": "../x.jpg" }]
        }),
    ] {
        assert!(parse(value).is_err());
    }
}

#[test]
fn rejects_invalid_parent_hierarchy() {
    for value in [
        json!({
            "version": 1,
            "items": [{
                "path": "ep.mkv",
                "kind": "series",
                "title": "Ep",
                "parentPath": "missing"
            }]
        }),
        json!({
            "version": 1,
            "items": [
                { "path": "parent", "kind": "series", "title": "Parent" },
                {
                    "path": "ep.mkv",
                    "kind": "series",
                    "title": "Ep",
                    "parentPath": "parent"
                }
            ]
        }),
        json!({
            "version": 1,
            "items": [{
                "path": "self",
                "kind": "series",
                "title": "Self",
                "isContainer": true,
                "parentPath": "self"
            }]
        }),
        json!({
            "version": 1,
            "items": [
                {
                    "path": "a",
                    "kind": "series",
                    "title": "A",
                    "isContainer": true,
                    "parentPath": "b"
                },
                {
                    "path": "b",
                    "kind": "series",
                    "title": "B",
                    "isContainer": true,
                    "parentPath": "a"
                }
            ]
        }),
    ] {
        assert!(parse(value).is_err());
    }
}

#[test]
fn accepts_nested_containers_and_episodes() {
    let document = parse(json!({
        "version": 1,
        "items": [
            { "path": "Series", "kind": "series", "title": "Series", "isContainer": true },
            {
                "path": "Series/Show",
                "kind": "series",
                "title": "Show",
                "isContainer": true,
                "parentPath": "Series"
            },
            {
                "path": "Series/Show/E01.mkv",
                "kind": "series",
                "title": "Ep",
                "parentPath": "Series/Show",
                "seasonNumber": 0,
                "episodeNumber": 0
            }
        ]
    }))
    .expect("nested hierarchy should parse");

    assert_eq!(document.items[2].season_number, Some(0));
    assert_eq!(document.items[2].episode_number, Some(0));
}

#[test]
fn validates_iso_utc_leap_years() {
    assert!(is_iso8601_utc("2024-02-29T23:59:59Z"));
    assert!(is_iso8601_utc("2026-12-15T10:00:00.123Z"));
    assert!(!is_iso8601_utc("2025-02-29T10:00:00Z"));
    assert!(!is_iso8601_utc("2026-12-15 10:00:00Z"));
    assert!(!is_iso8601_utc("2026-12-15T10:00:00"));
    assert!(!is_iso8601_utc("2026-13-15T10:00:00Z"));
}
