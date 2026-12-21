use serde::Serialize;

pub use super::shared::{MediaSummary, SeasonSummary, WatchStateBody};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaDetail {
    #[serde(flatten)]
    pub summary: MediaSummary,
    pub path: String,
    pub rating_url: Option<String>,
    pub banner_url: Option<String>,
    pub size_bytes: Option<i64>,
    pub watch_state: WatchStateBody,
    pub episodes: Vec<MediaSummary>,
    pub seasons: Vec<SeasonSummary>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaListResponse {
    pub items: Vec<MediaSummary>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    pub has_more: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TagItem {
    pub id: i64,
    pub name: String,
    pub count: i64,
}

#[derive(Debug, Serialize)]
pub struct TagsResponse {
    pub items: Vec<TagItem>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaMetadataBody {
    pub id: i64,
    pub description: Option<String>,
    pub tags: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryContainerItem {
    pub id: i64,
    pub title: String,
    pub parent_id: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct LibraryContainersResponse {
    pub items: Vec<LibraryContainerItem>,
}
