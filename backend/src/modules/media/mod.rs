mod models;
mod query;
mod routes;
pub(crate) mod shared;
mod store;

#[cfg(test)]
mod tests;

use axum::Router;
use axum::routing::get;

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(routes::list))
        .route("/{id}", get(routes::detail).patch(routes::patch_metadata))
}

pub fn tags_router() -> Router<AppState> {
    Router::new().route("/", get(routes::list_tags))
}

pub fn library_router() -> Router<AppState> {
    Router::new()
        .route("/containers", get(routes::library_containers))
        .route("/", get(routes::library_list))
        .route(
            "/{id}",
            get(routes::library_detail).patch(routes::patch_metadata),
        )
        .route("/{id}/seasons", get(routes::library_seasons))
}
