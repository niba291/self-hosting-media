use std::collections::{HashMap, HashSet};

use serde::Deserialize;

use crate::core::error::AppError;

const SUPPORTED_VERSION: i64 = 1;
const MIN_YEAR: i64 = 1800;
const MAX_YEAR: i64 = 2100;

#[derive(Debug, Clone, PartialEq)]
pub struct LibraryDocument {
    pub items: Vec<LibraryItem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpandMode {
    Direct,
    Recursive,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LibraryItem {
    pub path: String,
    pub kind: String,
    pub title: String,
    pub is_container: bool,
    pub expand_children: Option<ExpandMode>,
    pub parent_path: Option<String>,
    pub season_number: Option<i64>,
    pub episode_number: Option<i64>,
    pub year: Option<i64>,
    pub duration_secs: Option<f64>,
    pub description: Option<String>,
    pub rating_url: Option<String>,
    pub nsfw: bool,
    pub tags: Vec<String>,
    pub poster_path: Option<String>,
    pub banner_path: Option<String>,
    pub added_at: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawDocument {
    version: Option<i64>,
    items: Option<Vec<RawItem>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawItem {
    path: Option<String>,
    kind: Option<String>,
    title: Option<String>,
    is_container: Option<bool>,
    expand_children: Option<String>,
    parent_path: Option<String>,
    season_number: Option<i64>,
    episode_number: Option<i64>,
    year: Option<i64>,
    duration_secs: Option<f64>,
    description: Option<String>,
    rating_url: Option<String>,
    nsfw: Option<bool>,
    tags: Option<Vec<String>>,
    poster_path: Option<String>,
    banner_path: Option<String>,
    added_at: Option<String>,
}

pub fn parse_library(bytes: &[u8]) -> Result<LibraryDocument, AppError> {
    let raw: RawDocument = serde_json::from_slice(bytes)
        .map_err(|error| bad_request(format!("invalid library JSON: {error}")))?;

    let version = raw
        .version
        .ok_or_else(|| bad_request("invalid library JSON: version is required"))?;
    if version != SUPPORTED_VERSION {
        return Err(bad_request(format!(
            "invalid library JSON: unsupported version {version}"
        )));
    }

    let raw_items = raw
        .items
        .ok_or_else(|| bad_request("invalid library JSON: items is required"))?;

    let mut items = Vec::with_capacity(raw_items.len());
    let mut seen_paths: HashSet<String> = HashSet::new();

    for (index, raw_item) in raw_items.into_iter().enumerate() {
        let item = parse_item(raw_item, index)?;
        if !seen_paths.insert(item.path.clone()) {
            return Err(bad_request(format!(
                "invalid library JSON: duplicate path {:?}",
                item.path
            )));
        }
        items.push(item);
    }

    validate_parents(&items)?;

    Ok(LibraryDocument { items })
}

fn parse_item(raw: RawItem, index: usize) -> Result<LibraryItem, AppError> {
    let path = raw
        .path
        .ok_or_else(|| bad_request(format!("item {index}: path is required")))?;
    validate_path(&path, &format!("item {index} path"))?;

    let kind = raw
        .kind
        .ok_or_else(|| bad_request(format!("item {index}: kind is required")))?;
    let kind = match kind.trim() {
        "movie" | "series" | "short" | "video" => kind.trim().to_string(),
        other => {
            return Err(bad_request(format!("item {index}: unknown kind {other:?}")));
        }
    };

    let title = raw
        .title
        .ok_or_else(|| bad_request(format!("item {index}: title is required")))?;
    let title = title.trim();
    if title.is_empty() {
        return Err(bad_request(format!(
            "item {index}: title must not be empty"
        )));
    }

    let parent_path = match raw.parent_path {
        None => None,
        Some(parent_path) => {
            validate_path(&parent_path, &format!("item {index} parentPath"))?;
            Some(parent_path)
        }
    };

    let is_container = raw.is_container.unwrap_or(false);
    let expand_children = match raw.expand_children {
        None => None,
        Some(value) => {
            let mode = match value.as_str() {
                "direct" => ExpandMode::Direct,
                "recursive" => ExpandMode::Recursive,
                _ => {
                    return Err(bad_request(format!(
                        "item {index}: expandChildren must be \"direct\" or \"recursive\""
                    )));
                }
            };
            if !is_container {
                return Err(bad_request(format!(
                    "item {index}: expandChildren requires isContainer=true"
                )));
            }
            if kind != "short" && kind != "video" {
                return Err(bad_request(format!(
                    "item {index}: expandChildren requires kind short or video"
                )));
            }
            Some(mode)
        }
    };

    if let Some(season) = raw.season_number
        && season < 0
    {
        return Err(bad_request(format!(
            "item {index}: seasonNumber must not be negative"
        )));
    }
    if let Some(episode) = raw.episode_number
        && episode < 0
    {
        return Err(bad_request(format!(
            "item {index}: episodeNumber must not be negative"
        )));
    }
    if let Some(year) = raw.year
        && !(MIN_YEAR..=MAX_YEAR).contains(&year)
    {
        return Err(bad_request(format!(
            "item {index}: year must be between {MIN_YEAR} and {MAX_YEAR}"
        )));
    }
    if let Some(duration) = raw.duration_secs
        && (!duration.is_finite() || duration < 0.0)
    {
        return Err(bad_request(format!(
            "item {index}: durationSecs must be a non-negative number"
        )));
    }

    let rating_url = match raw.rating_url {
        None => None,
        Some(value) => {
            let trimmed = value.trim();
            if !is_http_url(trimmed) {
                return Err(bad_request(format!(
                    "item {index}: ratingUrl must start with http:// or https://"
                )));
            }
            Some(trimmed.to_string())
        }
    };

    let poster_path = match raw.poster_path {
        None => None,
        Some(value) => {
            validate_path(&value, &format!("item {index} posterPath"))?;
            Some(value)
        }
    };
    let banner_path = match raw.banner_path {
        None => None,
        Some(value) => {
            validate_path(&value, &format!("item {index} bannerPath"))?;
            Some(value)
        }
    };

    let added_at = match raw.added_at {
        None => None,
        Some(value) => {
            let trimmed = value.trim();
            if !is_iso8601_utc(trimmed) {
                return Err(bad_request(format!(
                    "item {index}: addedAt must be an ISO 8601 UTC timestamp"
                )));
            }
            Some(trimmed.to_string())
        }
    };

    Ok(LibraryItem {
        path,
        kind,
        title: title.to_string(),
        is_container,
        expand_children,
        parent_path,
        season_number: raw.season_number,
        episode_number: raw.episode_number,
        year: raw.year,
        duration_secs: raw.duration_secs,
        description: raw.description,
        rating_url,
        nsfw: raw.nsfw.unwrap_or(false),
        tags: normalize_tags(raw.tags.unwrap_or_default()),
        poster_path,
        banner_path,
        added_at,
    })
}

fn validate_parents(items: &[LibraryItem]) -> Result<(), AppError> {
    let index_by_path: HashMap<&str, usize> = items
        .iter()
        .enumerate()
        .map(|(index, item)| (item.path.as_str(), index))
        .collect();

    for (index, item) in items.iter().enumerate() {
        let Some(parent_path) = &item.parent_path else {
            continue;
        };
        if parent_path == &item.path {
            return Err(bad_request(format!(
                "item {index}: parentPath must not reference itself"
            )));
        }
        let Some(&parent_index) = index_by_path.get(parent_path.as_str()) else {
            return Err(bad_request(format!(
                "item {index}: parentPath {parent_path:?} does not exist"
            )));
        };
        if !items[parent_index].is_container {
            return Err(bad_request(format!(
                "item {index}: parentPath {parent_path:?} is not a container"
            )));
        }
    }

    for start in 0..items.len() {
        let mut visited: HashSet<usize> = HashSet::new();
        let mut current = Some(start);
        while let Some(index) = current {
            if !visited.insert(index) {
                return Err(bad_request(format!(
                    "item {start}: parentPath chain contains a cycle"
                )));
            }
            current = items[index]
                .parent_path
                .as_deref()
                .and_then(|path| index_by_path.get(path).copied());
        }
    }

    Ok(())
}

fn validate_path(value: &str, field: &str) -> Result<(), AppError> {
    if value.trim().is_empty() {
        return Err(bad_request(format!("{field} must not be empty")));
    }
    if value.contains('\\') || value.contains('\0') {
        return Err(bad_request(format!(
            "{field} must be a path with / separators"
        )));
    }
    for (index, segment) in value.split('/').enumerate() {
        let is_leading = index == 0 && value.starts_with('/');
        if segment == "." || segment == ".." || (segment.is_empty() && !is_leading) {
            return Err(bad_request(format!(
                "{field} must not be empty, contain . segments, or contain .. segments"
            )));
        }
    }
    Ok(())
}

fn normalize_tags(values: Vec<String>) -> Vec<String> {
    let mut normalized = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for value in values {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            continue;
        }
        let key = trimmed.to_lowercase();
        if seen.insert(key) {
            normalized.push(trimmed.to_string());
        }
    }
    normalized
}

fn is_http_url(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    lower
        .strip_prefix("http://")
        .or_else(|| lower.strip_prefix("https://"))
        .is_some_and(|rest| !rest.is_empty())
}

fn is_iso8601_utc(value: &str) -> bool {
    let Some(date_time) = value.strip_suffix('Z') else {
        return false;
    };
    let (date, time_with_fraction) = match date_time.split_once('T') {
        Some(parts) => parts,
        None => return false,
    };
    let time = time_with_fraction
        .split_once('.')
        .map(|(time, fraction)| {
            if fraction.is_empty() || !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
                return "";
            }
            time
        })
        .unwrap_or(time_with_fraction);
    if time.is_empty() {
        return false;
    }

    let date_parts: Vec<&str> = date.split('-').collect();
    if date_parts.len() != 3 || date_parts[0].len() != 4 {
        return false;
    }
    let Ok(year) = date_parts[0].parse::<u32>() else {
        return false;
    };
    let Some(month) = parse_two_digits(date_parts[1]) else {
        return false;
    };
    let Some(day) = parse_two_digits(date_parts[2]) else {
        return false;
    };
    if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
        return false;
    }

    let time_parts: Vec<&str> = time.split(':').collect();
    if time_parts.len() != 3 {
        return false;
    }
    let Some(hour) = parse_two_digits(time_parts[0]) else {
        return false;
    };
    let Some(minute) = parse_two_digits(time_parts[1]) else {
        return false;
    };
    let Some(second) = parse_two_digits(time_parts[2]) else {
        return false;
    };
    hour <= 23 && minute <= 59 && second <= 59
}

fn parse_two_digits(value: &str) -> Option<u32> {
    if value.len() != 2 || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        _ => 0,
    }
}

fn bad_request(message: impl Into<String>) -> AppError {
    AppError::BadRequest(message.into())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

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
        assert!(!item.nsfw);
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
                "nsfw": true,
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
        assert!(item.nsfw);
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
                "items": [{ "path": "a.mp4", "kind": "book", "title": "A" }]
            }),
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
}
