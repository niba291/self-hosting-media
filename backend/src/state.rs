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

    pub fn library_base(&self) -> &Path {
        self.config
            .library_json_path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."))
    }

    pub fn import_runtime(&self) -> &ImportRuntime {
        &self.import_runtime
    }
}
