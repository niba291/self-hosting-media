use std::collections::HashSet;

use serde::Deserialize;

use crate::core::error::AppError;

use super::item::{LibraryItem, parse_item};
use super::validation::{bad_request, validate_parents};

const SUPPORTED_VERSION: i64 = 1;

#[derive(Debug, Clone, PartialEq)]
pub struct LibraryDocument {
    pub items: Vec<LibraryItem>,
}

#[derive(Debug, Deserialize)]
struct RawDocument {
    version: Option<i64>,
    items: Option<Vec<super::item::RawItem>>,
}

pub fn parse_library(bytes: &[u8]) -> Result<LibraryDocument, AppError> {
    let raw: RawDocument = serde_json::from_slice(bytes)
        .map_err(|error| bad_request(format!("invalid library JSON: {error}")))?;

    let version = raw
        .version
        .ok_or_else(|| bad_request("invalid library JSON: version is required"))?;
    if version != SUPPORTED_VERSION {
        return Err(bad_request(format!(
            "invalid library JSON: unsupported version {version}"
        )));
    }

    let raw_items = raw
        .items
        .ok_or_else(|| bad_request("invalid library JSON: items is required"))?;

    let mut items = Vec::with_capacity(raw_items.len());
    let mut seen_paths: HashSet<String> = HashSet::new();

    for (index, raw_item) in raw_items.into_iter().enumerate() {
        let item = parse_item(raw_item, index)?;
        if !seen_paths.insert(item.path.clone()) {
            return Err(bad_request(format!(
                "invalid library JSON: duplicate path {:?}",
                item.path
            )));
        }
        items.push(item);
    }

    validate_parents(&items)?;

    Ok(LibraryDocument { items })
}
