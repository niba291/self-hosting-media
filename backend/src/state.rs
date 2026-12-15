use std::path::Path;
use std::sync::Arc;

use sqlx::SqlitePool;

use crate::config::Config;
use crate::modules::import::ImportRuntime;

#[derive(Clone)]
pub struct AppState {
    config: Arc<Config>,
    pool: SqlitePool,
    import_runtime: Arc<ImportRuntime>,
}

impl AppState {
    pub fn new(config: Arc<Config>, pool: SqlitePool) -> Self {
        Self {
            config,
            pool,
            import_runtime: Arc::new(ImportRuntime::default()),
        }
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

    pub fn import_runtime(&self) -> &ImportRuntime {
        &self.import_runtime
    }
}
