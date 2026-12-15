use std::path::Path;
use std::sync::Arc;

use sqlx::SqlitePool;
use tokio::sync::broadcast;

use crate::config::Config;
use crate::modules::import::ImportRuntime;

const EVENT_CHANNEL_CAPACITY: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportNotice {
    pub run_id: i64,
    pub found: i64,
    pub created: i64,
    pub updated: i64,
    pub removed: i64,
    pub expanded: i64,
    pub warnings: i64,
}

#[derive(Clone)]
pub struct AppState {
    config: Arc<Config>,
    pool: SqlitePool,
    import_runtime: Arc<ImportRuntime>,
    import_events: broadcast::Sender<ImportNotice>,
}

impl AppState {
    pub fn new(config: Arc<Config>, pool: SqlitePool) -> Self {
        let (import_events, _) = broadcast::channel(EVENT_CHANNEL_CAPACITY);
        Self {
            config,
            pool,
            import_runtime: Arc::new(ImportRuntime::default()),
            import_events,
        }
    }

    pub fn subscribe_import_events(&self) -> broadcast::Receiver<ImportNotice> {
        self.import_events.subscribe()
    }

    pub fn notify_import_finished(&self, notice: ImportNotice) {
        let _ = self.import_events.send(notice);
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    pub fn scan_root(&self) -> Option<&Path> {
        self.config.scan_root.as_deref()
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
