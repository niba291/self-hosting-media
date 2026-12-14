use axum::Json;
use axum::extract::{Path, Query, State};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::QueryBuilder;

use crate::core::error::AppError;
use crate::state::AppState;

use super::models::{MediaDetail, MediaListResponse, MediaSummary, TagItem, TagsResponse};
use super::query;
use super::store;

pub async fn list(
    State(state): State<AppState>,
    Query(params): Query<Vec<(String, String)>>,
) -> Result<Json<MediaListResponse>, AppError> {
    let filters = query::parse(params)?;
    let pool = state.pool();

    let mut count = QueryBuilder::new(
        "SELECT COUNT(*) FROM media LEFT JOIN watch_state ws ON ws.media_id = media.id WHERE 1 = 1",
    );
    query::apply_filters(&mut count, &filters);
    let total: i64 = count.build_query_scalar().fetch_one(pool).await?;

    let offset = (filters.page - 1).saturating_mul(filters.page_size);

    let mut builder = QueryBuilder::new(format!(
        "SELECT {}{} WHERE 1 = 1",
        store::MEDIA_COLUMNS,
        store::MEDIA_FROM
    ));
    query::apply_filters(&mut builder, &filters);
    builder.push(query::order_clause(&filters));
    builder.push(" LIMIT ").push_bind(filters.page_size);
    builder.push(" OFFSET ").push_bind(offset);

    let rows: Vec<store::MediaRow> = builder.build_query_as().fetch_all(pool).await?;

    let ids: Vec<i64> = rows.iter().map(|row| row.id).collect();
    let mut tags = store::load_tags_for(pool, &ids).await?;
    let items: Vec<MediaSummary> = rows
        .into_iter()
        .map(|row| {
            let media_tags = tags.remove(&row.id).unwrap_or_default();
            row.to_summary(media_tags)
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
    let pool = state.pool();

    let row = store::fetch_media_row(pool, id)
        .await?
        .ok_or_else(|| not_found(id))?;
    let tags = store::load_tags(pool, id).await?;
    let episodes = store::fetch_episodes(pool, id).await?;

    Ok(Json(row.to_detail(tags, episodes)))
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
}

#[derive(Debug)]
struct MediaChanges {
    title: Option<String>,
    description: Option<Option<String>>,
    kind: Option<String>,
    nsfw: Option<bool>,
    rating_url: Option<Option<String>>,
    tags: Option<Vec<String>>,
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

        Ok(MediaChanges {
            title,
            description,
            kind,
            nsfw: self.nsfw,
            rating_url,
            tags,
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
            sqlx::query("INSERT OR IGNORE INTO media_tags (media_id, tag_id) VALUES (?, ?)")
                .bind(id)
                .bind(tag_id)
                .execute(&mut *transaction)
                .await?;
        }
    }

    transaction.commit().await?;

    let row = store::fetch_media_row(pool, id)
        .await?
        .ok_or_else(|| not_found(id))?;
    let tags = store::load_tags(pool, id).await?;
    let episodes = store::fetch_episodes(pool, id).await?;

    Ok(Json(row.to_detail(tags, episodes)))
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
