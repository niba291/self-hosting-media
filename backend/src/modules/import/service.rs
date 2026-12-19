use std::fmt::Write as _;
use std::time::Instant;

use sha2::{Digest, Sha256};

use crate::core::error::AppError;
use crate::modules::thumbnail;
use crate::state::{AppState, ImportNotice};

use super::models::ImportResult;
use super::{parser, store};

pub async fn run_import(state: &AppState) -> Result<ImportResult, AppError> {
    let runtime = state.import_runtime();
    let _guard = runtime
        .try_start()
        .ok_or_else(|| AppError::Conflict("an import is already running".to_string()))?;

    match run_import_inner(state).await {
        Ok(result) => {
            runtime.clear_error();
            Ok(result)
        }
        Err(error) => {
            runtime.set_error(error.to_string());
            Err(error)
        }
    }
}

async fn run_import_inner(state: &AppState) -> Result<ImportResult, AppError> {
    let started = Instant::now();
    let (document, json_hash) = match state.scan_root() {
        Some(scan_root) => {
            let document = crate::modules::scan::generate_document(scan_root).await?;
            let source = document
                .items
                .iter()
                .map(|item| item.path.as_str())
                .collect::<Vec<_>>()
                .join("\n");
            (document, sha256_hex(source.as_bytes()))
        }
        None => {
            let json_path = &state.config().library_json_path;
            let bytes = tokio::fs::read(json_path).await.map_err(|error| {
                if error.kind() == std::io::ErrorKind::NotFound {
                    AppError::BadRequest(format!(
                        "library JSON not found at {}",
                        json_path.display()
                    ))
                } else {
                    AppError::BadRequest(format!(
                        "failed to read library JSON at {}: {error}",
                        json_path.display()
                    ))
                }
            })?;

            let document = parser::parse_library(&bytes)?;
            let json_hash = sha256_hex(&bytes);
            (document, json_hash)
        }
    };
    let existing_durations: std::collections::HashMap<String, (Option<i64>, Option<f64>)> =
        sqlx::query_as::<_, (String, Option<i64>, Option<f64>)>(
            "SELECT path, mtime, duration_secs FROM media",
        )
        .fetch_all(state.pool())
        .await?
        .into_iter()
        .map(|(path, mtime, duration)| (path, (mtime, duration)))
        .collect();
    let prepared = store::prepare(document, state.library_base(), &existing_durations).await;

    for prepared_item in &prepared.items {
        if let Some(warning) = &prepared_item.warning {
            tracing::warn!(
                path = %prepared_item.item.path,
                warning = %warning,
                "library item unavailable"
            );
        }
    }

    let outcome = match store::persist(state.pool(), &prepared, &json_hash).await {
        Ok(outcome) => outcome,
        Err(error) => {
            tracing::error!(error = %error, "library import persistence failed");
            let message = "library import persistence failed";
            if let Err(record_error) = store::record_error_run(
                state.pool(),
                Some(&json_hash),
                prepared.items.len() as i64,
                message,
            )
            .await
            {
                tracing::error!(error = %record_error, "failed to record import error run");
            }
            return Err(AppError::from(error));
        }
    };

    state.notify_import_finished(ImportNotice {
        run_id: outcome.run_id,
        found: outcome.found,
        created: outcome.created,
        updated: outcome.updated,
        removed: outcome.removed,
        expanded: outcome.expanded,
        warnings: outcome.warnings,
    });

    if state.config().clear_thumb_cache_on_import
        && let Err(error) = thumbnail::clear_cache(state).await
    {
        tracing::warn!(error = %error, "failed to clear thumbnail cache after import");
    }

    Ok(ImportResult {
        run_id: outcome.run_id,
        found: outcome.found,
        created: outcome.created,
        updated: outcome.updated,
        removed: outcome.removed,
        expanded: outcome.expanded,
        warnings: outcome.warnings,
        errors: outcome.errors,
        duration_ms: started.elapsed().as_millis() as u64,
        message: outcome.message,
    })
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let raw: &[u8] = digest.as_ref();
    let mut hex = String::with_capacity(raw.len() * 2);
    for byte in raw {
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}
