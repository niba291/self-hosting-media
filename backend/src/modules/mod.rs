use axum::Router;

use crate::state::AppState;

pub mod autoimport;
pub mod events;
pub mod health;
pub mod import;
pub mod media;
pub mod scan;
pub mod shorts;
pub mod stream;
pub mod thumbnail;
pub mod watch;

pub fn router() -> Router<AppState> {
    let media = media::router()
        .merge(stream::router())
        .merge(thumbnail::router())
        .merge(watch::router());

    Router::new()
        .nest("/health", health::router())
        .nest("/media", media)
        .nest("/library", media::library_router())
        .nest("/tags", media::tags_router())
        .nest("/import", import::router())
        .nest("/events", events::router())
        .nest("/continue-watching", watch::continue_router())
        .nest("/shorts", shorts::router())
}
