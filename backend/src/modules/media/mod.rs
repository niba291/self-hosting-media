mod models;
mod query;
mod routes;
mod store;

#[cfg(test)]
mod tests;

use axum::Router;
use axum::routing::get;

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/", get(routes::list)).route(
        "/{id}",
        get(routes::detail)
            .patch(routes::update)
            .delete(routes::delete),
    )
}

pub fn tags_router() -> Router<AppState> {
    Router::new().route("/", get(routes::list_tags))
}

pub fn library_router() -> Router<AppState> {
    Router::new()
        .route("/folders", get(routes::library_folders))
        .route("/", get(routes::library_list))
        .route("/{id}", get(routes::library_detail))
        .route("/{id}/seasons", get(routes::library_seasons))
}
