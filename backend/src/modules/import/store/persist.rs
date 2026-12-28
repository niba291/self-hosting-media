use std::collections::HashMap;

use sqlx::SqlitePool;

use super::media::{ExistingMedia, cleanup_orphan_tags, delete_absent, match_moved, persist_items};
use super::runs::{import_message, record_run};
use super::{PersistOutcome, PreparedImport};

pub async fn persist(
    pool: &SqlitePool,
    prepared: &PreparedImport,
    source_hash: &str,
) -> Result<PersistOutcome, sqlx::Error> {
    let started_at: String = sqlx::query_scalar("SELECT strftime('%Y-%m-%dT%H:%M:%SZ', 'now')")
        .fetch_one(pool)
        .await?;

    let existing = load_existing(pool).await?;
    let moved = match_moved(&existing, &prepared.items);
    let mut transaction = pool.begin().await?;

    let (created, updated) =
        persist_items(&mut transaction, &existing, &moved, &prepared.items).await?;
    let removed = delete_absent(&mut transaction, &existing, &moved, &prepared.items).await?;
    cleanup_orphan_tags(&mut transaction).await?;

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
    let run_id = record_run(&mut transaction, &started_at, source_hash, &outcome).await?;
    transaction.commit().await?;

    Ok(PersistOutcome { run_id, ..outcome })
}

async fn load_existing(pool: &SqlitePool) -> Result<HashMap<String, ExistingMedia>, sqlx::Error> {
    Ok(
        sqlx::query_as::<_, (String, i64, i64, Option<i64>, Option<i64>)>(
            "SELECT path, id, is_container, size_bytes, mtime FROM media",
        )
        .fetch_all(pool)
        .await?
        .into_iter()
        .map(|(path, id, is_container, size_bytes, mtime)| {
            (
                path,
                ExistingMedia {
                    id,
                    is_container: is_container != 0,
                    size_bytes,
                    mtime,
                },
            )
        })
        .collect(),
    )
}
