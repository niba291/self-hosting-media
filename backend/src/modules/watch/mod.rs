mod body;
mod continue_watching;
mod models;
mod routes;
mod store;

#[cfg(test)]
mod tests;

use axum::Router;
use axum::routing::{get, put};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/{id}/watch-state",
        put(routes::put_watch_state).patch(routes::patch_watch_state),
    )
}

pub fn continue_router() -> Router<AppState> {
    Router::new().route("/", get(continue_watching::continue_watching))
}
