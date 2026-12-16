pub(crate) mod parser;
mod store;

#[cfg(test)]
mod tests;

use std::fmt::Write as _;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use axum::Json;
use axum::Router;
use axum::extract::State;
use axum::routing::{get, post};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::core::error::AppError;
use crate::modules::thumbnail;
use crate::state::{AppState, ImportNotice};

#[derive(Default)]
pub struct ImportRuntime {
    running: AtomicBool,
    last_error: Mutex<Option<String>>,
}

impl ImportRuntime {
    pub fn try_start(&self) -> Option<ImportGuard<'_>> {
        self.running
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()
            .map(|_| ImportGuard { runtime: self })
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Acquire)
    }

    pub fn last_error(&self) -> Option<String> {
        self.last_error
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .clone()
    }

    fn set_error(&self, message: String) {
        *self
            .last_error
            .lock()
            .unwrap_or_else(|error| error.into_inner()) = Some(message);
    }

    fn clear_error(&self) {
        *self
            .last_error
            .lock()
            .unwrap_or_else(|error| error.into_inner()) = None;
    }

    fn finish(&self) {
        self.running.store(false, Ordering::Release);
    }
}

pub struct ImportGuard<'a> {
    runtime: &'a ImportRuntime,
}

impl Drop for ImportGuard<'_> {
    fn drop(&mut self) {
        self.runtime.finish();
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub run_id: i64,
    pub found: i64,
    pub created: i64,
    pub updated: i64,
    pub removed: i64,
    pub expanded: i64,
    pub warnings: i64,
    pub errors: i64,
    pub duration_ms: u64,
    pub message: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportStatusResponse {
    pub running: bool,
    pub last_error: Option<String>,
    pub last_run: Option<ImportRunSummary>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportRunSummary {
    pub id: i64,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub json_hash: Option<String>,
    pub found: i64,
    pub created: i64,
    pub updated: i64,
    pub removed: i64,
    pub expanded: i64,
    pub warnings: i64,
    pub errors: i64,
    pub status: String,
    pub message: Option<String>,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", post(import_handler))
        .route("/status", get(status_handler))
}

async fn import_handler(State(state): State<AppState>) -> Result<Json<ImportResult>, AppError> {
    Ok(Json(run_import(&state).await?))
}

async fn status_handler(
    State(state): State<AppState>,
) -> Result<Json<ImportStatusResponse>, AppError> {
    let runtime = state.import_runtime();
    let last_run = fetch_latest_run(&state).await?;
    Ok(Json(ImportStatusResponse {
        running: runtime.is_running(),
        last_error: runtime.last_error(),
        last_run,
    }))
}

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
        .await
        .unwrap_or_default()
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

async fn fetch_latest_run(state: &AppState) -> Result<Option<ImportRunSummary>, AppError> {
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
        "SELECT id, started_at, ended_at, json_hash, found, created, updated, removed, expanded, \
         warnings, errors, status, message FROM import_runs ORDER BY id DESC LIMIT 1",
    )
    .fetch_optional(state.pool())
    .await?;

    Ok(row.map(
        |(
            id,
            started_at,
            ended_at,
            json_hash,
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
            json_hash,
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

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let raw: &[u8] = digest.as_ref();
    let mut hex = String::with_capacity(raw.len() * 2);
    for byte in raw {
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}
