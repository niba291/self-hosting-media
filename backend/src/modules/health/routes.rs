use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::state::AppState;

#[derive(Serialize)]
struct HealthBody {
    status: &'static str,
    version: &'static str,
    database: &'static str,
    #[serde(rename = "mediaRoot")]
    media_root: String,
}

pub async fn health(State(state): State<AppState>) -> Response {
    let database_ok = sqlx::query_scalar::<_, i64>("SELECT 1")
        .fetch_one(state.pool())
        .await
        .is_ok();
    if !database_ok {
        tracing::warn!("health check: database unavailable");
    }

    let media_root = state.media_root();
    let media_ok = media_root.is_dir();
    if !media_ok {
        tracing::warn!(
            path = %media_root.display(),
            "health check: media root missing"
        );
    }

    let ok = database_ok && media_ok;
    let body = HealthBody {
        status: if ok { "ok" } else { "degraded" },
        version: env!("CARGO_PKG_VERSION"),
        database: if database_ok { "ok" } else { "error" },
        media_root: media_root.display().to_string(),
    };
    let status = if ok {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };

    (status, Json(body)).into_response()
}
