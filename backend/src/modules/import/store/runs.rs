use sqlx::{Sqlite, SqlitePool, Transaction};

use super::PersistOutcome;

pub(super) async fn record_run(
    transaction: &mut Transaction<'_, Sqlite>,
    started_at: &str,
    source_hash: &str,
    outcome: &PersistOutcome,
) -> Result<i64, sqlx::Error> {
    let result = sqlx::query(
        "INSERT INTO import_runs (started_at, ended_at, source_hash, found, created, updated, removed, \
         warnings, errors, expanded, status, message) \
         VALUES (?, strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), ?, ?, ?, ?, ?, ?, ?, ?, 'ok', ?)",
    )
    .bind(started_at)
    .bind(source_hash)
    .bind(outcome.found)
    .bind(outcome.created)
    .bind(outcome.updated)
    .bind(outcome.removed)
    .bind(outcome.warnings)
    .bind(outcome.errors)
    .bind(outcome.expanded)
    .bind(outcome.message.as_deref())
    .execute(&mut **transaction)
    .await?;
    Ok(result.last_insert_rowid())
}

pub async fn record_error_run(
    pool: &SqlitePool,
    source_hash: Option<&str>,
    found: i64,
    message: &str,
) -> Result<i64, sqlx::Error> {
    let result = sqlx::query(
        "INSERT INTO import_runs (started_at, ended_at, source_hash, found, errors, status, message) \
         VALUES (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), \
         strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), ?, ?, 1, 'error', ?)",
    )
    .bind(source_hash)
    .bind(found)
    .bind(message)
    .execute(pool)
    .await?;
    Ok(result.last_insert_rowid())
}

pub(super) fn import_message(warnings: i64) -> Option<String> {
    if warnings == 0 {
        None
    } else {
        Some(format!("imported with {warnings} warning(s)"))
    }
}
