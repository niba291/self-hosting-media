use std::path::Path;
use std::sync::Arc;

use sqlx::SqlitePool;

use crate::config::Config;

#[derive(Clone)]
pub struct AppState {
    config: Arc<Config>,
    pool: SqlitePool,
}

impl AppState {
    pub fn new(config: Arc<Config>, pool: SqlitePool) -> Self {
        Self { config, pool }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    pub fn media_root(&self) -> &Path {
        &self.config.media_root
    }
}
