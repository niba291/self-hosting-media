use sqlx::{QueryBuilder, Sqlite};

use super::super::shared::apply_exclude_container_ids;
use super::filters::{MediaFilters, SortField, SortOrder};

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
        SortField::Favorited => {
            let favorited =
                "COALESCE(ws.favorited_at, CASE WHEN ws.favorite = 1 THEN ws.updated_at END)";
            format!(
                " ORDER BY {favorited} IS NULL ASC, {favorited} {direction}, media.id {direction}"
            )
        }
    }
}

pub(super) fn escape_like(value: &str) -> String {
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
