use crate::core::error::AppError;
use crate::state::AppState;

use super::models::ImportRunSummary;

pub(super) async fn fetch_latest_run(
    state: &AppState,
) -> Result<Option<ImportRunSummary>, AppError> {
    let row = sqlx::query_as::<
        _,
        (
            i64,
            String,
            Option<String>,
            Option<String>,
            i64,
            i64,
            i64,
            i64,
            i64,
            i64,
            i64,
            String,
            Option<String>,
        ),
    >(
        "SELECT id, started_at, ended_at, source_hash, found, created, updated, removed, expanded, \
         warnings, errors, status, message FROM import_runs ORDER BY id DESC LIMIT 1",
    )
    .fetch_optional(state.pool())
    .await?;

    Ok(row.map(
        |(
            id,
            started_at,
            ended_at,
            source_hash,
            found,
            created,
            updated,
            removed,
            expanded,
            warnings,
            errors,
            status,
            message,
        )| ImportRunSummary {
            id,
            started_at,
            ended_at,
            source_hash,
            found,
            created,
            updated,
            removed,
            expanded,
            warnings,
            errors,
            status,
            message,
        },
    ))
}
