use std::path::Path;

use super::super::generate::{self, GenerationError};
use super::super::models::Variant;
use super::super::resolve::MediaSource;
use crate::state::AppState;

pub(super) async fn render_variant(
    state: &AppState,
    source: &MediaSource,
    variant: Variant,
    width: u32,
    tmp_file: &Path,
) -> Result<(), GenerationError> {
    let timeout = state.config().thumb_timeout;

    match variant {
        Variant::Thumbnail => {
            match generate::render(variant, &source.path, tmp_file, "0.1", width, timeout).await {
                Ok(()) => Ok(()),
                Err(GenerationError::NoOutput) => {
                    let _ = tokio::fs::remove_file(tmp_file).await;
                    generate::render(variant, &source.path, tmp_file, "0", width, timeout).await
                }
                Err(err) => Err(err),
            }
        }
        Variant::Banner => {
            let seek = match source.duration_secs {
                Some(duration) if duration > 0.0 => format!("{:.3}", duration * 0.2),
                _ => "0.1".to_string(),
            };
            generate::render(variant, &source.path, tmp_file, &seek, width, timeout).await
        }
    }
}
