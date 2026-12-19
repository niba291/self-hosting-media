use std::path::Path;
use std::time::Duration;

use super::super::generate::GenerationError;

pub(super) async fn marker_message(path: &Path, ttl: Duration) -> Option<String> {
    let metadata = tokio::fs::metadata(path).await.ok()?;
    let age = metadata.modified().ok()?.elapsed().ok()?;
    if age > ttl {
        let _ = tokio::fs::remove_file(path).await;
        return None;
    }

    let message = tokio::fs::read_to_string(path).await.unwrap_or_default();
    Some(if message.trim().is_empty() {
        "thumbnail generation failed recently".to_string()
    } else {
        message
    })
}

pub(super) async fn record_failure(fail_file: &Path, retry_file: &Path, err: &GenerationError) {
    let message = err.message();
    if err.is_transient() {
        let _ = tokio::fs::write(retry_file, message).await;
    } else {
        let _ = tokio::fs::write(fail_file, message).await;
    }
}
