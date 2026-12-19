use crate::modules::import::parser::LibraryItem;

mod expansion;
mod media;
mod persist;
mod prepare;
mod runs;

pub use persist::persist;
pub use prepare::prepare;
pub use runs::record_error_run;

#[derive(Debug)]
pub struct PreparedItem {
    pub item: LibraryItem,
    pub available: bool,
    pub size_bytes: Option<i64>,
    pub mtime: Option<i64>,
    pub warning: Option<String>,
}

#[derive(Debug)]
pub struct PreparedImport {
    pub items: Vec<PreparedItem>,
    pub warnings: i64,
    pub expanded: i64,
}

#[derive(Debug)]
pub struct PersistOutcome {
    pub run_id: i64,
    pub found: i64,
    pub created: i64,
    pub updated: i64,
    pub removed: i64,
    pub expanded: i64,
    pub warnings: i64,
    pub errors: i64,
    pub message: Option<String>,
}

#[cfg(test)]
mod tests;
