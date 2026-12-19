mod artwork;
mod cache;
mod generate;
mod models;
mod resolve;
mod response;
mod routes;

#[cfg(test)]
mod tests;

use crate::state::AppState;
pub use routes::router;

pub(super) use models::{BANNER_HEIGHT, Variant};
#[cfg(test)]
pub(super) use response::if_none_match_matches;
#[cfg(test)]
pub(super) use routes::parse_width;

pub async fn clear_cache(state: &AppState) -> std::io::Result<()> {
    let dir = &state.config().thumb_cache_dir;
    let mut entries = match tokio::fs::read_dir(dir).await {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    while let Some(entry) = entries.next_entry().await? {
        let path = entry.path();
        if entry.file_type().await?.is_dir() {
            tokio::fs::remove_dir_all(path).await?;
        } else {
            tokio::fs::remove_file(path).await?;
        }
    }
    Ok(())
}
