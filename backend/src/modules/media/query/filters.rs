use crate::core::error::AppError;

use super::super::shared::{bad_request, parse_excluded_container_id, push_excluded_container_id};

const DEFAULT_PAGE: i64 = 1;
const DEFAULT_PAGE_SIZE: i64 = 40;
const MAX_PAGE_SIZE: i64 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortField {
    Title,
    Added,
    Year,
    LastWatched,
    Favorited,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortOrder {
    Asc,
    Desc,
}

#[derive(Debug, Clone)]
pub struct MediaFilters {
    pub tags: Vec<String>,
    pub q: Option<String>,
    pub status: Option<String>,
    pub favorite: Option<bool>,
    pub parent_id: Option<i64>,
    pub include_containers: bool,
    pub only_containers: bool,
    pub top_level: bool,
    pub folder: Option<String>,
    pub exclude_container_ids: Vec<i64>,
    pub sort: SortField,
    pub order: SortOrder,
    pub page: i64,
    pub page_size: i64,
}

impl Default for MediaFilters {
    fn default() -> Self {
        Self {
            tags: Vec::new(),
            q: None,
            status: None,
            favorite: None,
            parent_id: None,
            include_containers: true,
            only_containers: false,
            top_level: false,
            folder: None,
            exclude_container_ids: Vec::new(),
            sort: SortField::Added,
            order: SortOrder::Desc,
            page: DEFAULT_PAGE,
            page_size: DEFAULT_PAGE_SIZE,
        }
    }
}

pub fn parse(raw: Vec<(String, String)>) -> Result<MediaFilters, AppError> {
    let mut filters = MediaFilters::default();

    for (key, value) in raw {
        match key.as_str() {
            "tag" => {
                let tag = value.trim().to_string();
                if !tag.is_empty() && !filters.tags.contains(&tag) {
                    filters.tags.push(tag);
                }
            }
            "q" => {
                let trimmed = value.trim();
                filters.q = if trimmed.is_empty() {
                    None
                } else {
                    Some(trimmed.to_string())
                };
            }
            "status" => {
                filters.status = Some(parse_status(&value)?);
            }
            "favorite" => {
                filters.favorite = Some(parse_bool("favorite", &value)?);
            }
            "parentId" => {
                let parent_id = parse_i64("parentId", &value)?;
                filters.parent_id = Some(parent_id);
            }
            "includeContainers" => {
                filters.include_containers = parse_bool("includeContainers", &value)?;
            }
            "onlyContainers" => {
                filters.only_containers = parse_bool("onlyContainers", &value)?;
            }
            "topLevel" => {
                filters.top_level = parse_bool("topLevel", &value)?;
            }
            "folder" => {
                let folder = value.trim().to_string();
                filters.folder = if folder.is_empty() {
                    None
                } else {
                    Some(folder)
                };
            }
            "excludeContainerIds" => {
                let id = parse_excluded_container_id(&value)?;
                push_excluded_container_id(&mut filters.exclude_container_ids, id);
            }
            "sort" => {
                filters.sort = parse_sort(&value)?;
            }
            "order" => {
                filters.order = parse_order(&value)?;
            }
            "page" => {
                let page = parse_i64("page", &value)?;
                if page < 1 {
                    return Err(bad_request("page must be at least 1"));
                }
                filters.page = page;
            }
            "pageSize" => {
                let page_size = parse_i64("pageSize", &value)?;
                if !(1..=MAX_PAGE_SIZE).contains(&page_size) {
                    return Err(bad_request(format!(
                        "pageSize must be between 1 and {MAX_PAGE_SIZE}"
                    )));
                }
                filters.page_size = page_size;
            }
            _ => {}
        }
    }

    Ok(filters)
}

fn parse_status(value: &str) -> Result<String, AppError> {
    let value = value.trim();
    match value {
        "none" | "watching" | "watched" | "dropped" => Ok(value.to_string()),
        other => Err(bad_request(format!("invalid status {other:?}"))),
    }
}

fn parse_sort(value: &str) -> Result<SortField, AppError> {
    match value.trim() {
        "title" => Ok(SortField::Title),
        "added" => Ok(SortField::Added),
        "year" => Ok(SortField::Year),
        "lastWatched" => Ok(SortField::LastWatched),
        "favorited" => Ok(SortField::Favorited),
        other => Err(bad_request(format!("invalid sort {other:?}"))),
    }
}

fn parse_order(value: &str) -> Result<SortOrder, AppError> {
    match value.trim() {
        "asc" => Ok(SortOrder::Asc),
        "desc" => Ok(SortOrder::Desc),
        other => Err(bad_request(format!("invalid order {other:?}"))),
    }
}

pub fn parse_bool(name: &str, value: &str) -> Result<bool, AppError> {
    match value.trim() {
        "true" | "1" => Ok(true),
        "false" | "0" => Ok(false),
        other => Err(bad_request(format!(
            "invalid boolean for {name}: {other:?}"
        ))),
    }
}

fn parse_i64(name: &str, value: &str) -> Result<i64, AppError> {
    value
        .trim()
        .parse::<i64>()
        .map_err(|_| bad_request(format!("invalid number for {name}: {value:?}")))
}
