mod inference;
mod store;
mod walker;

#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use axum::Json;
use axum::Router;
use axum::body::Bytes;
use axum::extract::State;
use axum::routing::{get, post};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

use crate::core::error::AppError;
use crate::state::AppState;

use self::store::PersistResult;
use self::walker::ExistingFile;

static SCAN_RUNNING: AtomicBool = AtomicBool::new(false);

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", post(scan_handler))
        .route("/status", get(status_handler))
}

struct ScanGuard(&'static AtomicBool);

impl ScanGuard {
    fn acquire(flag: &'static AtomicBool) -> Option<Self> {
        flag.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()
            .map(|_| Self(flag))
    }
}

impl Drop for ScanGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

#[derive(Debug, Default, Deserialize)]
struct ScanRequest {
    #[serde(default)]
    full: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ScanResponse {
    run_id: i64,
    found: i64,
    created: i64,
    updated: i64,
    missing: i64,
    errors: i64,
    duration_ms: u64,
    message: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ScanStatusResponse {
    running: bool,
    last_run: Option<ScanRunSummary>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ScanRunSummary {
    id: i64,
    started_at: String,
    ended_at: Option<String>,
    found: i64,
    created: i64,
    updated: i64,
    missing: i64,
    errors: i64,
    message: Option<String>,
}

type ScanRunRow = (
    i64,
    String,
    Option<String>,
    i64,
    i64,
    i64,
    i64,
    i64,
    Option<String>,
);

async fn scan_handler(
    State(state): State<AppState>,
    body: Bytes,
) -> Result<Json<ScanResponse>, AppError> {
    let request = parse_scan_request(&body)?;
    let guard = ScanGuard::acquire(&SCAN_RUNNING)
        .ok_or_else(|| AppError::Conflict("a scan is already running".to_string()))?;
    let (tx, rx) = tokio::sync::oneshot::channel();
    tokio::spawn(async move {
        let response = run_scan(&state, request.full).await;
        let _ = tx.send(response);
        drop(guard);
    });
    let response = rx
        .await
        .map_err(|_| AppError::Internal("scan task failed".to_string()))??;
    Ok(Json(response))
}

async fn status_handler(
    State(state): State<AppState>,
) -> Result<Json<ScanStatusResponse>, AppError> {
    let running = SCAN_RUNNING.load(Ordering::Acquire);
    let last_run = latest_run(state.pool(), running).await?;
    Ok(Json(ScanStatusResponse { running, last_run }))
}

fn parse_scan_request(body: &[u8]) -> Result<ScanRequest, AppError> {
    if body.iter().all(|byte| byte.is_ascii_whitespace()) {
        return Ok(ScanRequest::default());
    }
    serde_json::from_slice(body)
        .map_err(|error| AppError::BadRequest(format!("invalid scan request body: {error}")))
}

async fn run_scan(state: &AppState, full: bool) -> Result<ScanResponse, AppError> {
    let started = Instant::now();
    let run_id = start_run(state.pool()).await?;
    let existing = load_existing(state.pool()).await?;
    let existing_containers = load_existing_containers(state.pool()).await?;

    let media_root = state.media_root().to_path_buf();
    let max_depth = state.config().scan_max_depth;
    let walk = match tokio::task::spawn_blocking(move || {
        walker::walk(
            &media_root,
            max_depth,
            full,
            &existing,
            &existing_containers,
        )
    })
    .await
    {
        Ok(walk) => walk,
        Err(error) => {
            tracing::error!(error = %error, run_id, "scan task failed");
            fail_run(state.pool(), run_id, "scan task failed").await;
            return Err(AppError::Internal("scan task failed".to_string()));
        }
    };

    let found = walk.files.len() as i64;
    let errors = walk.errors as i64;

    let persist = match store::persist(state.pool(), &walk).await {
        Ok(result) => result,
        Err(error) => {
            tracing::error!(error = %error, run_id, "scan persistence failed");
            fail_run(state.pool(), run_id, "scan persistence failed").await;
            return Err(AppError::from(error));
        }
    };

    let message = scan_message(errors);
    let duration_ms = started.elapsed().as_millis() as u64;
    finish_run(
        state.pool(),
        run_id,
        found,
        &persist,
        errors,
        message.as_deref(),
    )
    .await?;

    Ok(ScanResponse {
        run_id,
        found,
        created: persist.created,
        updated: persist.updated,
        missing: persist.missing,
        errors,
        duration_ms,
        message,
    })
}

fn scan_message(errors: i64) -> Option<String> {
    if errors == 0 {
        None
    } else {
        Some(format!("completed with {errors} error(s)"))
    }
}

async fn start_run(pool: &SqlitePool) -> Result<i64, AppError> {
    let result = sqlx::query(
        "INSERT INTO scan_runs (started_at) VALUES (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))",
    )
    .execute(pool)
    .await?;
    Ok(result.last_insert_rowid())
}

async fn finish_run(
    pool: &SqlitePool,
    run_id: i64,
    found: i64,
    persist: &PersistResult,
    errors: i64,
    message: Option<&str>,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE scan_runs SET ended_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), found = ?, \
         created = ?, updated = ?, missing = ?, errors = ?, message = ? WHERE id = ?",
    )
    .bind(found)
    .bind(persist.created)
    .bind(persist.updated)
    .bind(persist.missing)
    .bind(errors)
    .bind(message)
    .bind(run_id)
    .execute(pool)
    .await?;
    Ok(())
}

async fn fail_run(pool: &SqlitePool, run_id: i64, message: &str) {
    let result = sqlx::query(
        "UPDATE scan_runs SET ended_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), message = ? \
         WHERE id = ?",
    )
    .bind(message)
    .bind(run_id)
    .execute(pool)
    .await;
    if let Err(error) = result {
        tracing::error!(error = %error, run_id, "failed to update scan run");
    }
}

async fn load_existing(pool: &SqlitePool) -> Result<HashMap<String, ExistingFile>, AppError> {
    let rows = sqlx::query_as::<_, (String, Option<i64>, Option<i64>, Option<f64>)>(
        "SELECT path, mtime, size_bytes, duration_secs FROM media WHERE is_container = 0",
    )
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|(path, mtime, size, duration)| {
            (
                path,
                ExistingFile {
                    mtime,
                    size,
                    duration,
                },
            )
        })
        .collect())
}

async fn load_existing_containers(pool: &SqlitePool) -> Result<HashSet<String>, AppError> {
    let rows = sqlx::query_scalar::<_, String>("SELECT path FROM media WHERE is_container = 1")
        .fetch_all(pool)
        .await?;

    Ok(rows.into_iter().collect())
}

async fn latest_run(pool: &SqlitePool, running: bool) -> Result<Option<ScanRunSummary>, AppError> {
    if running {
        let active = fetch_run(
            pool,
            "SELECT id, started_at, ended_at, found, created, updated, missing, errors, message \
             FROM scan_runs WHERE ended_at IS NULL ORDER BY id DESC LIMIT 1",
        )
        .await?;
        if active.is_some() {
            return Ok(active);
        }
    }

    fetch_run(
        pool,
        "SELECT id, started_at, ended_at, found, created, updated, missing, errors, message \
         FROM scan_runs ORDER BY id DESC LIMIT 1",
    )
    .await
}

async fn fetch_run(pool: &SqlitePool, query: &str) -> Result<Option<ScanRunSummary>, AppError> {
    let row = sqlx::query_as::<_, ScanRunRow>(query)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(
        |(id, started_at, ended_at, found, created, updated, missing, errors, message)| {
            ScanRunSummary {
                id,
                started_at,
                ended_at,
                found,
                created,
                updated,
                missing,
                errors,
                message,
            }
        },
    ))
}
