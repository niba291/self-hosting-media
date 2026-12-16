use serde::Serialize;

pub use crate::modules::media::shared::MediaSummary;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortsResponse {
    pub items: Vec<MediaSummary>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    pub has_more: bool,
}
