use sqlx::{QueryBuilder, Sqlite, SqlitePool};

use crate::core::error::AppError;

pub fn iso8601_utc(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(separated) = trimmed.split_once(' ') {
        format!("{}T{}Z", separated.0, separated.1)
    } else if trimmed.ends_with('Z') {
        trimmed.to_string()
    } else if trimmed.contains('T') {
        format!("{trimmed}Z")
    } else {
        trimmed.to_string()
    }
}

pub fn parse_id(raw_id: &str) -> Result<i64, AppError> {
    raw_id
        .parse::<i64>()
        .map_err(|_| bad_request(format!("invalid media id {raw_id:?}")))
}

pub fn not_found(id: i64) -> AppError {
    AppError::NotFound(format!("media {id} not found"))
}

pub fn bad_request(message: impl Into<String>) -> AppError {
    AppError::BadRequest(message.into())
}

pub fn parse_excluded_container_id(value: &str) -> Result<i64, AppError> {
    let id = value
        .trim()
        .parse::<i64>()
        .map_err(|_| bad_request(format!("invalid container id {value:?}")))?;
    if id <= 0 {
        return Err(bad_request("container id must be positive"));
    }
    Ok(id)
}

pub fn push_excluded_container_id(ids: &mut Vec<i64>, id: i64) {
    if !ids.contains(&id) {
        ids.push(id);
    }
}

pub fn parse_excluded_container_ids(params: &[(String, String)]) -> Result<Vec<i64>, AppError> {
    let mut ids = Vec::new();
    for (key, value) in params {
        if key == "excludeContainerIds" {
            let id = parse_excluded_container_id(value)?;
            push_excluded_container_id(&mut ids, id);
        }
    }
    Ok(ids)
}

pub fn apply_exclude_container_ids(builder: &mut QueryBuilder<'_, Sqlite>, ids: &[i64]) {
    if ids.is_empty() {
        return;
    }
    builder.push(" AND media.id NOT IN (");
    {
        let mut separated = builder.separated(", ");
        for id in ids {
            separated.push_bind(*id);
        }
    }
    builder.push(")");
}

pub async fn expand_excluded_container_ids(
    pool: &SqlitePool,
    ids: &[i64],
) -> Result<Vec<i64>, sqlx::Error> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let mut builder =
        QueryBuilder::new("WITH RECURSIVE excluded(id) AS (SELECT id FROM media WHERE id IN (");
    {
        let mut separated = builder.separated(", ");
        for id in ids {
            separated.push_bind(*id);
        }
    }
    builder.push(
        ") UNION SELECT m.id FROM media m JOIN excluded e ON m.parent_id = e.id) SELECT id FROM excluded",
    );
    builder.build_query_scalar::<i64>().fetch_all(pool).await
}
