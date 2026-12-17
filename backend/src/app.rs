use axum::Json;
use axum::Router;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use serde_json::{Value, json};
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use crate::core::error::AppError;
use crate::modules;
use crate::state::AppState;

const ENDPOINTS: &[&str] = &[
    "/api/health",
    "/api/library",
    "/api/library/containers",
    "/api/library/{id}",
    "/api/library/{id}/seasons",
    "/api/media",
    "/api/media/{id}",
    "/api/media/{id}/stream",
    "/api/media/{id}/thumbnail",
    "/api/media/{id}/banner",
    "/api/media/{id}/watch-state",
    "/api/import",
    "/api/import/status",
    "/api/events",
    "/api/shorts",
    "/api/continue-watching",
    "/api/tags",
];

pub fn create_app(state: AppState) -> Router {
    tracing::debug!(
        library_base = %state.library_base().display(),
        thumb_cache_dir = %state.config().thumb_cache_dir.display(),
        "building application router"
    );

    Router::new()
        .route("/", get(root))
        .nest("/api", modules::router())
        .fallback(not_found)
        .method_not_allowed_fallback(method_not_allowed)
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .with_state(state)
}

async fn root() -> Json<Value> {
    Json(json!({
        "name": "self-hosting-media",
        "version": env!("CARGO_PKG_VERSION"),
        "endpoints": ENDPOINTS,
    }))
}

async fn not_found() -> Response {
    AppError::NotFound("route not found".to_string()).into_response()
}

async fn method_not_allowed() -> Response {
    AppError::MethodNotAllowed("method not allowed".to_string()).into_response()
}
