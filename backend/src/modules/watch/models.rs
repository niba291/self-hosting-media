use serde::Serialize;

pub use crate::modules::media::shared::{MediaSummary, WatchStateBody};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContinueItem {
    pub media: MediaSummary,
    pub position_secs: f64,
    pub duration_secs: f64,
    pub progress_pct: f64,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
pub struct ContinueResponse {
    pub items: Vec<ContinueItem>,
}
