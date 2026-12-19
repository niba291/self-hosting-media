use axum::Json;
use axum::Router;
use axum::extract::State;
use axum::routing::{get, post};

use crate::core::error::AppError;
use crate::state::AppState;

use super::models::{ImportResult, ImportStatusResponse};
use super::service::run_import;
use super::status::fetch_latest_run;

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
