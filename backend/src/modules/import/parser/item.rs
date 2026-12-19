use serde::Deserialize;

use crate::core::error::AppError;

use super::validation::{bad_request, is_http_url, is_iso8601_utc, normalize_tags, validate_path};

const MIN_YEAR: i64 = 1800;
const MAX_YEAR: i64 = 2100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpandMode {
    Direct,
    Recursive,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LibraryItem {
    pub path: String,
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
    pub tags: Vec<String>,
    pub poster_path: Option<String>,
    pub banner_path: Option<String>,
    pub added_at: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RawItem {
    path: Option<String>,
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
    tags: Option<Vec<String>>,
    poster_path: Option<String>,
    banner_path: Option<String>,
    added_at: Option<String>,
}

pub(super) fn parse_item(raw: RawItem, index: usize) -> Result<LibraryItem, AppError> {
    let path = raw
        .path
        .ok_or_else(|| bad_request(format!("item {index}: path is required")))?;
    validate_path(&path, &format!("item {index} path"))?;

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
        tags: normalize_tags(raw.tags.unwrap_or_default()),
        poster_path,
        banner_path,
        added_at,
    })
}
