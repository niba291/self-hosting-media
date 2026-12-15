use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaSummary {
    pub id: i64,
    pub title: String,
    pub kind: String,
    pub year: Option<i64>,
    pub nsfw: bool,
    pub episode_number: Option<i64>,
    pub season_number: Option<i64>,
    pub parent_id: Option<i64>,
    pub parent_title: Option<String>,
    pub is_container: bool,
    pub available: bool,
    pub duration_secs: Option<f64>,
    pub thumbnail_url: Option<String>,
    pub poster_url: Option<String>,
    pub backdrop_url: Option<String>,
    pub episode_count: Option<i64>,
    pub season_count: Option<i64>,
    pub tags: Vec<String>,
    pub progress_pct: f64,
    pub watch_status: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchStateBody {
    pub position_secs: f64,
    pub duration_secs: Option<f64>,
    pub status: String,
    pub favorite: bool,
    pub updated_at: String,
}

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
