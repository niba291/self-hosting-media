use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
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
    pub description: Option<String>,
    /// Poster (vertical). Served by the thumbnail endpoint, which resolves
    /// sidecar `poster.jpg` files and, for containers, the first episode.
    pub thumbnail_url: Option<String>,
    pub poster_url: Option<String>,
    /// Backdrop (16:9) for detail headers. Same endpoint family as banner.
    pub backdrop_url: Option<String>,
    /// Only set on series/anime containers: total episodes across seasons.
    pub episode_count: Option<i64>,
    /// Only set on series/anime containers: number of seasons with episodes.
    pub season_count: Option<i64>,
    pub tags: Vec<String>,
    pub progress_pct: f64,
    pub watch_status: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeasonSummary {
    pub season_number: i64,
    pub title: Option<String>,
    pub episodes: Vec<MediaSummary>,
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
pub struct MediaDetail {
    #[serde(flatten)]
    pub summary: MediaSummary,
    pub path: String,
    pub rating_url: Option<String>,
    pub banner_url: Option<String>,
    pub size_bytes: Option<i64>,
    pub watch_state: WatchStateBody,
    /// Flat episode list (kept for compatibility), season-major order.
    pub episodes: Vec<MediaSummary>,
    /// Episodes grouped by season; empty unless this is a series/anime.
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
pub struct LibraryFolderItem {
    pub folder: String,
    pub count: i64,
}

#[derive(Debug, Serialize)]
pub struct LibraryFoldersResponse {
    pub items: Vec<LibraryFolderItem>,
}
