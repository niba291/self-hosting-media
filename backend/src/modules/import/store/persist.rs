use std::collections::HashMap;

use sqlx::SqlitePool;

use super::media::{delete_absent, persist_items, replace_seasons};
use super::runs::{import_message, record_run};
use super::{PersistOutcome, PreparedImport};

pub async fn persist(
    pool: &SqlitePool,
    prepared: &PreparedImport,
    json_hash: &str,
) -> Result<PersistOutcome, sqlx::Error> {
    let started_at: String = sqlx::query_scalar("SELECT strftime('%Y-%m-%dT%H:%M:%SZ', 'now')")
        .fetch_one(pool)
        .await?;

    let existing = load_existing_ids(pool).await?;
    let mut transaction = pool.begin().await?;

    let (path_to_id, created, updated) =
        persist_items(&mut transaction, &existing, &prepared.items).await?;
    replace_seasons(&mut transaction, &prepared.items, &path_to_id).await?;
    let removed = delete_absent(&mut transaction, &existing, &prepared.items).await?;

    let outcome = PersistOutcome {
        run_id: 0,
        found: prepared.items.len() as i64,
        created,
        updated,
        removed,
        expanded: prepared.expanded,
        warnings: prepared.warnings,
        errors: 0,
        message: import_message(prepared.warnings),
    };
    let run_id = record_run(&mut transaction, &started_at, json_hash, &outcome).await?;
    transaction.commit().await?;

    Ok(PersistOutcome { run_id, ..outcome })
}

async fn load_existing_ids(pool: &SqlitePool) -> Result<HashMap<String, i64>, sqlx::Error> {
    Ok(
        sqlx::query_as::<_, (String, i64)>("SELECT path, id FROM media")
            .fetch_all(pool)
            .await?
            .into_iter()
            .collect(),
    )
}
