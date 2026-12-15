use std::convert::Infallible;
use std::time::Duration;

use axum::Router;
use axum::extract::State;
use axum::response::sse::{Event, KeepAlive, KeepAliveStream, Sse};
use axum::routing::get;
use tokio::sync::{broadcast, mpsc};
use tokio_stream::wrappers::ReceiverStream;

use crate::state::{AppState, ImportNotice};

pub fn router() -> Router<AppState> {
    Router::new().route("/", get(stream))
}

pub async fn stream(
    State(state): State<AppState>,
) -> Sse<KeepAliveStream<ReceiverStream<Result<Event, Infallible>>>> {
    let mut receiver = state.subscribe_import_events();
    let (tx, rx) = mpsc::channel::<Result<Event, Infallible>>(64);
    tokio::spawn(async move {
        loop {
            match receiver.recv().await {
                Ok(notice) => {
                    if tx.send(Ok(notice_event(&notice))).await.is_err() {
                        break;
                    }
                }
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => break,
            }
        }
    });
    Sse::new(ReceiverStream::new(rx)).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text("keep-alive"),
    )
}

fn notice_event(notice: &ImportNotice) -> Event {
    let data = serde_json::json!({
        "runId": notice.run_id,
        "found": notice.found,
        "created": notice.created,
        "updated": notice.updated,
        "removed": notice.removed,
        "expanded": notice.expanded,
        "warnings": notice.warnings,
    })
    .to_string();
    Event::default()
        .event("import-finished")
        .id(notice.run_id.to_string())
        .data(data)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use axum::Router;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use sqlx::SqlitePool;
    use tower::ServiceExt;

    use super::*;
    use crate::config::Config;

    fn test_state() -> AppState {
        let pool = SqlitePool::connect_lazy("sqlite::memory:").expect("pool");
        AppState::new(
            Arc::new(Config {
                bind_addr: "127.0.0.1:0".parse().expect("bind addr"),
                database_url: "sqlite::memory:".to_string(),
                thumb_cache_dir: std::env::temp_dir(),
                library_json_path: std::env::temp_dir().join("library.json"),
                import_on_startup: false,
                watch_library: false,
                scan_root: None,
                clear_thumb_cache_on_import: false,
                thumb_width: 320,
                thumb_cache_limit_bytes: 512 * 1024 * 1024,
                thumb_concurrency: 2,
                thumb_timeout: Duration::from_secs(10),
            }),
            pool,
        )
    }

    #[tokio::test]
    async fn subscribers_receive_import_notices() {
        let state = test_state();
        let mut receiver = state.subscribe_import_events();
        let notice = ImportNotice {
            run_id: 7,
            found: 10,
            created: 3,
            updated: 5,
            removed: 2,
            expanded: 4,
            warnings: 1,
        };
        state.notify_import_finished(notice.clone());
        let received = receiver.recv().await.expect("notice");
        assert_eq!(received, notice);
    }

    #[tokio::test]
    async fn events_endpoint_opens_event_stream() {
        let state = test_state();
        let app = Router::new().nest("/events", router()).with_state(state);
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/events")
                    .body(Body::empty())
                    .expect("request should build"),
            )
            .await
            .expect("response should succeed");
        assert_eq!(response.status(), StatusCode::OK);
        let content_type = response
            .headers()
            .get("content-type")
            .expect("content type")
            .to_str()
            .expect("content type utf8");
        assert!(
            content_type.starts_with("text/event-stream"),
            "{content_type}"
        );
    }
}
