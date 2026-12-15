use axum::Json;
use axum::extract::{Path, Query, State};
use sqlx::QueryBuilder;

use crate::core::error::AppError;
use crate::state::AppState;

use super::models::{
    LibraryFolderItem, LibraryFoldersResponse, MediaDetail, MediaListResponse, MediaSummary,
    TagItem, TagsResponse,
};
use super::query;
use super::store;

pub async fn list(
    State(state): State<AppState>,
    Query(params): Query<Vec<(String, String)>>,
) -> Result<Json<MediaListResponse>, AppError> {
    let filters = query::parse(params)?;
    list_impl(&state, &filters).await
}

pub async fn library_list(
    State(state): State<AppState>,
    Query(params): Query<Vec<(String, String)>>,
) -> Result<Json<MediaListResponse>, AppError> {
    let mut filters = query::parse(params)?;
    filters.top_level = true;
    list_impl(&state, &filters).await
}

pub async fn library_folders(
    State(state): State<AppState>,
    Query(params): Query<Vec<(String, String)>>,
) -> Result<Json<LibraryFoldersResponse>, AppError> {
    let filters = query::parse(params)?;
    let pool = state.pool();

    let mut builder =
        QueryBuilder::new("SELECT path, is_container FROM media WHERE parent_id IS NULL");
    match filters.nsfw {
        query::NsfwFilter::Exclude => {
            builder.push(" AND nsfw = 0");
        }
        query::NsfwFilter::Only => {
            builder.push(" AND nsfw = 1");
        }
        query::NsfwFilter::Include => {}
    }

    let rows: Vec<(String, i64)> = builder.build_query_as().fetch_all(pool).await?;

    let mut counts: std::collections::HashMap<String, i64> = std::collections::HashMap::new();
    for (path, is_container) in rows {
        let folder = query::folder_category_of_path(&path, is_container != 0);
        *counts.entry(folder).or_insert(0) += 1;
    }

    let mut items: Vec<LibraryFolderItem> = counts
        .into_iter()
        .map(|(folder, count)| LibraryFolderItem { folder, count })
        .collect();
    items.sort_by(|left, right| {
        right
            .count
            .cmp(&left.count)
            .then_with(|| left.folder.to_lowercase().cmp(&right.folder.to_lowercase()))
    });

    Ok(Json(LibraryFoldersResponse { items }))
}

async fn list_impl(
    state: &AppState,
    filters: &query::MediaFilters,
) -> Result<Json<MediaListResponse>, AppError> {
    let pool = state.pool();

    let mut count = QueryBuilder::new(
        "SELECT COUNT(*) FROM media LEFT JOIN watch_state ws ON ws.media_id = media.id WHERE 1 = 1",
    );
    query::apply_filters(&mut count, filters);
    let total: i64 = count.build_query_scalar().fetch_one(pool).await?;

    let offset = (filters.page - 1).saturating_mul(filters.page_size);

    let mut builder = QueryBuilder::new(format!(
        "SELECT {}{} WHERE 1 = 1",
        store::MEDIA_COLUMNS,
        store::MEDIA_FROM
    ));
    query::apply_filters(&mut builder, filters);
    builder.push(query::order_clause(filters));
    builder.push(" LIMIT ").push_bind(filters.page_size);
    builder.push(" OFFSET ").push_bind(offset);

    let rows: Vec<store::MediaRow> = builder.build_query_as().fetch_all(pool).await?;

    let ids: Vec<i64> = rows.iter().map(|row| row.id).collect();
    let container_ids: Vec<i64> = rows
        .iter()
        .filter(|row| row.is_container != 0)
        .map(|row| row.id)
        .collect();
    let mut tags = store::load_tags_for(pool, &ids).await?;
    let aggregates = store::load_container_aggregates(pool, &container_ids).await?;
    let items: Vec<MediaSummary> = rows
        .into_iter()
        .map(|row| {
            let media_tags = tags.remove(&row.id).unwrap_or_default();
            let aggregate = aggregates.get(&row.id);
            row.to_summary(media_tags, aggregate)
        })
        .collect();

    let has_more = offset.saturating_add(items.len() as i64) < total;

    Ok(Json(MediaListResponse {
        items,
        total,
        page: filters.page,
        page_size: filters.page_size,
        has_more,
    }))
}

pub async fn detail(
    State(state): State<AppState>,
    Path(raw_id): Path<String>,
) -> Result<Json<MediaDetail>, AppError> {
    let id = parse_id(&raw_id)?;
    Ok(Json(load_detail(state.pool(), id).await?))
}

pub async fn library_detail(
    State(state): State<AppState>,
    Path(raw_id): Path<String>,
) -> Result<Json<MediaDetail>, AppError> {
    let id = parse_id(&raw_id)?;
    Ok(Json(load_detail(state.pool(), id).await?))
}

pub async fn library_seasons(
    State(state): State<AppState>,
    Path(raw_id): Path<String>,
) -> Result<Json<Vec<super::models::SeasonSummary>>, AppError> {
    let id = parse_id(&raw_id)?;
    let pool = state.pool();
    let detail = load_detail(pool, id).await?;
    Ok(Json(detail.seasons))
}

async fn load_detail(pool: &sqlx::SqlitePool, id: i64) -> Result<MediaDetail, AppError> {
    let row = store::fetch_media_row(pool, id)
        .await?
        .ok_or_else(|| not_found(id))?;
    let tags = store::load_tags(pool, id).await?;
    let episodes = store::fetch_episodes(pool, id).await?;
    let aggregates = if row.is_container != 0 {
        store::load_container_aggregates(pool, &[id]).await?
    } else {
        std::collections::HashMap::new()
    };
    let aggregate = aggregates.get(&id);
    let seasons = if row.is_container != 0 {
        store::fetch_seasons(pool, id, episodes.clone()).await?
    } else {
        Vec::new()
    };

    Ok(row.to_detail(tags, episodes, seasons, aggregate))
}

pub async fn list_tags(State(state): State<AppState>) -> Result<Json<TagsResponse>, AppError> {
    let rows = sqlx::query_as::<_, (i64, String, i64)>(
        "SELECT t.id, t.name, COUNT(mt.media_id) AS count FROM tags t JOIN media_tags mt ON mt.tag_id = t.id GROUP BY t.id, t.name ORDER BY count DESC, t.name COLLATE NOCASE ASC, t.name ASC",
    )
    .fetch_all(state.pool())
    .await?;

    let items = rows
        .into_iter()
        .map(|(id, name, count)| TagItem { id, name, count })
        .collect();

    Ok(Json(TagsResponse { items }))
}

fn parse_id(raw_id: &str) -> Result<i64, AppError> {
    raw_id
        .parse::<i64>()
        .map_err(|_| bad_request(format!("invalid media id {raw_id:?}")))
}

fn not_found(id: i64) -> AppError {
    AppError::NotFound(format!("media {id} not found"))
}

fn bad_request(message: impl Into<String>) -> AppError {
    AppError::BadRequest(message.into())
}
