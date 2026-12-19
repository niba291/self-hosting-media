use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub run_id: i64,
    pub found: i64,
    pub created: i64,
    pub updated: i64,
    pub removed: i64,
    pub expanded: i64,
    pub warnings: i64,
    pub errors: i64,
    pub duration_ms: u64,
    pub message: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportStatusResponse {
    pub running: bool,
    pub last_error: Option<String>,
    pub last_run: Option<ImportRunSummary>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportRunSummary {
    pub id: i64,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub source_hash: Option<String>,
    pub found: i64,
    pub created: i64,
    pub updated: i64,
    pub removed: i64,
    pub expanded: i64,
    pub warnings: i64,
    pub errors: i64,
    pub status: String,
    pub message: Option<String>,
}
