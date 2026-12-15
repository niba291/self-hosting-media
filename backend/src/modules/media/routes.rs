use axum::Json;
use axum::extract::{Path, Query, State};
use serde::Deserialize;
use serde_json::{Value, json};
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

/// Library listing: only top-level entities (movies, series/anime containers,
/// shorts and videos) — never individual episode files. Shorts also appear in
/// the `/api/shorts` feed, but in the library grid they show like any other kind.
pub async fn library_list(
    State(state): State<AppState>,
    Query(params): Query<Vec<(String, String)>>,
) -> Result<Json<MediaListResponse>, AppError> {
    let mut filters = query::parse(params)?;
    filters.top_level = true;
    list_impl(&state, &filters).await
}

/// Distinct folder categories among top-level library entities, with counts,
/// for the folder filter chips in the library tab. Respects `nsfw`.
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

/// Library detail for one entity: identical payload to `GET /api/media/{id}`,
/// including `seasons[].episodes[]` for series/anime.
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
    // Seasons group a copy of the flat list; episodes themselves are shared.
    let seasons = if row.is_container != 0 {
        store::fetch_seasons(pool, id, episodes.clone()).await?
    } else {
        Vec::new()
    };

    Ok(row.to_detail(tags, episodes, seasons, aggregate))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMediaRequest {
    #[serde(default, deserialize_with = "double_option")]
    title: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    description: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    kind: Option<Option<String>>,
    #[serde(default)]
    nsfw: Option<bool>,
    #[serde(default, deserialize_with = "double_option")]
    rating_url: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    tags: Option<Option<Vec<String>>>,
    #[serde(default, deserialize_with = "double_option")]
    season_number: Option<Option<i64>>,
    #[serde(default, deserialize_with = "double_option")]
    episode_number: Option<Option<i64>>,
}

#[derive(Debug)]
struct MediaChanges {
    title: Option<String>,
    description: Option<Option<String>>,
    kind: Option<String>,
    nsfw: Option<bool>,
    rating_url: Option<Option<String>>,
    tags: Option<Vec<String>>,
    season_number: Option<Option<i64>>,
    episode_number: Option<Option<i64>>,
}

impl UpdateMediaRequest {
    fn into_changes(self) -> Result<MediaChanges, AppError> {
        let title = match self.title {
            None => None,
            Some(None) => return Err(bad_request("title cannot be null")),
            Some(Some(value)) => {
                let trimmed = value.trim();
                if trimmed.is_empty() {
                    return Err(bad_request("title cannot be empty"));
                }
                Some(trimmed.to_string())
            }
        };

        let description = self.description;

        let kind = match self.kind {
            None => None,
            Some(None) => return Err(bad_request("kind cannot be null")),
            Some(Some(value)) => Some(query::parse_kind(&value)?),
        };

        let rating_url = match self.rating_url {
            None => None,
            Some(None) => Some(None),
            Some(Some(value)) => {
                let trimmed = value.trim();
                if !is_http_url(trimmed) {
                    return Err(bad_request("ratingUrl must start with http:// or https://"));
                }
                Some(Some(trimmed.to_string()))
            }
        };

        let tags = match self.tags {
            None => None,
            Some(None) => return Err(bad_request("tags cannot be null")),
            Some(Some(values)) => {
                let mut cleaned: Vec<String> = Vec::new();
                for value in values {
                    let trimmed = value.trim();
                    let normalized = trimmed.to_lowercase();
                    if trimmed.is_empty()
                        || cleaned
                            .iter()
                            .any(|existing: &String| existing.to_lowercase() == normalized)
                    {
                        continue;
                    }
                    cleaned.push(trimmed.to_string());
                }
                Some(cleaned)
            }
        };

        let season_number = match self.season_number {
            None => None,
            Some(value) => {
                if let Some(season) = value
                    && season < 0
                {
                    return Err(bad_request("seasonNumber must not be negative"));
                }
                Some(value)
            }
        };

        let episode_number = match self.episode_number {
            None => None,
            Some(value) => {
                if let Some(episode) = value
                    && episode < 0
                {
                    return Err(bad_request("episodeNumber must not be negative"));
                }
                Some(value)
            }
        };

        Ok(MediaChanges {
            title,
            description,
            kind,
            nsfw: self.nsfw,
            rating_url,
            tags,
            season_number,
            episode_number,
        })
    }
}

pub async fn update(
    State(state): State<AppState>,
    Path(raw_id): Path<String>,
    Json(body): Json<UpdateMediaRequest>,
) -> Result<Json<MediaDetail>, AppError> {
    let id = parse_id(&raw_id)?;
    let changes = body.into_changes()?;
    let pool = state.pool();

    let mut transaction = pool.begin().await?;

    let mut builder = QueryBuilder::new("UPDATE media SET updated_at = datetime('now')");
    if let Some(title) = &changes.title {
        builder.push(", title = ").push_bind(title.clone());
    }
    if let Some(description) = &changes.description {
        builder
            .push(", description = ")
            .push_bind(description.clone());
    }
    if let Some(kind) = &changes.kind {
        builder.push(", kind = ").push_bind(kind.clone());
        builder.push(", kind_source = 'manual'");
    }
    if let Some(nsfw) = changes.nsfw {
        builder
            .push(", nsfw = ")
            .push_bind(if nsfw { 1 } else { 0 });
    }
    if let Some(rating_url) = &changes.rating_url {
        builder
            .push(", rating_url = ")
            .push_bind(rating_url.clone());
    }
    if let Some(season_number) = &changes.season_number {
        builder.push(", season_number = ").push_bind(*season_number);
    }
    if let Some(episode_number) = &changes.episode_number {
        builder
            .push(", episode_number = ")
            .push_bind(*episode_number);
    }
    builder.push(" WHERE id = ").push_bind(id);

    let result = builder.build().execute(&mut *transaction).await?;
    if result.rows_affected() == 0 {
        return Err(not_found(id));
    }

    if let Some(tags) = &changes.tags {
        sqlx::query("DELETE FROM media_tags WHERE media_id = ?")
            .bind(id)
            .execute(&mut *transaction)
            .await?;

        for name in tags {
            sqlx::query("INSERT OR IGNORE INTO tags (name) VALUES (?)")
                .bind(name)
                .execute(&mut *transaction)
                .await?;
            let tag_id: i64 = sqlx::query_scalar("SELECT id FROM tags WHERE name = ?")
                .bind(name)
                .fetch_one(&mut *transaction)
                .await?;
            sqlx::query(
                "INSERT OR IGNORE INTO media_tags (media_id, tag_id, source) VALUES (?, ?, 'manual')",
            )
            .bind(id)
            .bind(tag_id)
            .execute(&mut *transaction)
            .await?;
        }
    }

    if let Some(Some(season_number)) = changes.season_number {
        let parent_id: Option<i64> = sqlx::query_scalar("SELECT parent_id FROM media WHERE id = ?")
            .bind(id)
            .fetch_optional(&mut *transaction)
            .await?
            .flatten();
        if let Some(parent_id) = parent_id {
            sqlx::query("INSERT OR IGNORE INTO seasons (series_id, season_number) VALUES (?, ?)")
                .bind(parent_id)
                .bind(season_number)
                .execute(&mut *transaction)
                .await?;
        }
    }

    transaction.commit().await?;

    Ok(Json(load_detail(pool, id).await?))
}

pub async fn delete(
    State(state): State<AppState>,
    Path(raw_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let id = parse_id(&raw_id)?;

    let result = sqlx::query("DELETE FROM media WHERE id = ?")
        .bind(id)
        .execute(state.pool())
        .await?;
    if result.rows_affected() == 0 {
        return Err(not_found(id));
    }

    Ok(Json(json!({ "id": id, "deleted": true })))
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

fn double_option<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

fn is_http_url(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://")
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
