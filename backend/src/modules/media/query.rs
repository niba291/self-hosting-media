use sqlx::{QueryBuilder, Sqlite};

use crate::core::error::AppError;

use super::shared::{
    apply_exclude_container_ids, bad_request, parse_excluded_container_id,
    push_excluded_container_id,
};

const DEFAULT_PAGE: i64 = 1;
const DEFAULT_PAGE_SIZE: i64 = 40;
const MAX_PAGE_SIZE: i64 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortField {
    Title,
    Added,
    Year,
    LastWatched,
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

pub fn apply_filters(builder: &mut QueryBuilder<'_, Sqlite>, filters: &MediaFilters) {
    if !filters.tags.is_empty() {
        builder.push(
            " AND (SELECT COUNT(DISTINCT t.id) FROM media_tags mt JOIN tags t ON t.id = mt.tag_id WHERE mt.media_id = media.id AND t.name COLLATE NOCASE IN (",
        );
        {
            let mut separated = builder.separated(", ");
            for tag in &filters.tags {
                separated.push_bind(tag.clone());
            }
        }
        builder.push(")) = ");
        builder.push_bind(filters.tags.len() as i64);
    }

    if let Some(query) = &filters.q {
        let pattern = format!("%{}%", escape_like(query));
        builder.push(" AND (media.title LIKE ");
        builder.push_bind(pattern.clone());
        builder.push(" ESCAPE '\\' OR media.description LIKE ");
        builder.push_bind(pattern);
        builder.push(" ESCAPE '\\')");
    }

    if let Some(status) = &filters.status {
        builder.push(" AND ws.status = ");
        builder.push_bind(status.clone());
    }

    if let Some(favorite) = filters.favorite {
        builder.push(" AND COALESCE(ws.favorite, 0) = ");
        builder.push_bind(if favorite { 1 } else { 0 });
    }

    if let Some(parent_id) = filters.parent_id {
        builder.push(" AND media.parent_id = ");
        builder.push_bind(parent_id);
    }

    if !filters.include_containers {
        builder.push(" AND media.is_container = 0");
    }

    if filters.only_containers {
        builder.push(" AND media.is_container = 1");
    }

    if filters.top_level {
        builder.push(" AND media.parent_id IS NULL");
    }

    apply_folder_filter(builder, filters.folder.as_deref());
    apply_exclude_container_ids(builder, &filters.exclude_container_ids);
}

pub const ROOT_FOLDER: &str = "__root__";

fn apply_folder_filter(builder: &mut QueryBuilder<'_, Sqlite>, folder: Option<&str>) {
    let Some(folder) = folder else {
        return;
    };
    if folder == ROOT_FOLDER {
        builder.push(" AND media.path NOT LIKE '%/%'");
    } else if folder.eq_ignore_ascii_case("folders") {
        builder.push(" AND substr(media.path, 1, 8) = 'folders/'");
        builder.push(" AND media.path NOT LIKE '%/%/%'");
    } else {
        builder.push(" AND (media.path = ");
        builder.push_bind(folder.to_string());
        builder.push(" OR substr(media.path, 1, length(");
        builder.push_bind(folder.to_string());
        builder.push(") + 1) = ");
        builder.push_bind(format!("{folder}/"));
        builder.push(")");
    }
}

pub fn order_clause(filters: &MediaFilters) -> String {
    let direction = match filters.order {
        SortOrder::Asc => "ASC",
        SortOrder::Desc => "DESC",
    };

    match filters.sort {
        SortField::Added => format!(" ORDER BY media.created_at {direction}, media.id {direction}"),
        SortField::Title => {
            format!(" ORDER BY media.title COLLATE NOCASE {direction}, media.id {direction}")
        }
        SortField::Year => format!(
            " ORDER BY media.year IS NULL ASC, media.year {direction}, media.id {direction}"
        ),
        SortField::LastWatched => format!(
            " ORDER BY ws.updated_at IS NULL ASC, ws.updated_at {direction}, media.id {direction}"
        ),
    }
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

fn escape_like(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '\\' => escaped.push_str("\\\\"),
            '%' => escaped.push_str("\\%"),
            '_' => escaped.push_str("\\_"),
            other => escaped.push(other),
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_like_wildcards() {
        assert_eq!(escape_like("100%_a\\b"), "100\\%\\_a\\\\b");
    }

    #[test]
    fn parses_defaults_from_empty_query() {
        let filters = parse(Vec::new()).expect("empty query should parse");
        assert_eq!(filters.page, 1);
        assert_eq!(filters.page_size, 40);
        assert!(filters.include_containers);
        assert_eq!(filters.sort, SortField::Added);
        assert_eq!(filters.order, SortOrder::Desc);
    }

    #[test]
    fn deduplicates_repeated_tags() {
        let filters = parse(vec![
            ("tag".to_string(), "drama".to_string()),
            ("tag".to_string(), " drama ".to_string()),
        ])
        .expect("query should parse");
        assert_eq!(filters.tags, vec!["drama"]);
    }

    #[test]
    fn parses_and_deduplicates_excluded_container_ids() {
        let filters = parse(vec![
            ("excludeContainerIds".to_string(), " 5 ".to_string()),
            ("excludeContainerIds".to_string(), "5".to_string()),
            ("excludeContainerIds".to_string(), "7".to_string()),
        ])
        .expect("query should parse");
        assert_eq!(filters.exclude_container_ids, vec![5, 7]);
        assert!(parse(vec![("excludeContainerIds".to_string(), "0".to_string())]).is_err());
        assert!(parse(vec![("excludeContainerIds".to_string(), "abc".to_string())]).is_err());
    }
}
