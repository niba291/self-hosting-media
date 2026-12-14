use axum::Router;

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
}

pub fn continue_router() -> Router<AppState> {
    Router::new()
}
