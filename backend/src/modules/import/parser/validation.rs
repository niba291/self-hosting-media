use std::collections::{HashMap, HashSet};

use crate::core::error::AppError;

use super::item::LibraryItem;

pub(super) fn validate_parents(items: &[LibraryItem]) -> Result<(), AppError> {
    let index_by_path: HashMap<&str, usize> = items
        .iter()
        .enumerate()
        .map(|(index, item)| (item.path.as_str(), index))
        .collect();

    for (index, item) in items.iter().enumerate() {
        let Some(parent_path) = &item.parent_path else {
            continue;
        };
        if parent_path == &item.path {
            return Err(bad_request(format!(
                "item {index}: parentPath must not reference itself"
            )));
        }
        let Some(&parent_index) = index_by_path.get(parent_path.as_str()) else {
            return Err(bad_request(format!(
                "item {index}: parentPath {parent_path:?} does not exist"
            )));
        };
        if !items[parent_index].is_container {
            return Err(bad_request(format!(
                "item {index}: parentPath {parent_path:?} is not a container"
            )));
        }
    }

    for start in 0..items.len() {
        let mut visited: HashSet<usize> = HashSet::new();
        let mut current = Some(start);
        while let Some(index) = current {
            if !visited.insert(index) {
                return Err(bad_request(format!(
                    "item {start}: parentPath chain contains a cycle"
                )));
            }
            current = items[index]
                .parent_path
                .as_deref()
                .and_then(|path| index_by_path.get(path).copied());
        }
    }

    Ok(())
}

pub(super) fn validate_path(value: &str, field: &str) -> Result<(), AppError> {
    if value.trim().is_empty() {
        return Err(bad_request(format!("{field} must not be empty")));
    }
    if value.contains('\\') || value.contains('\0') {
        return Err(bad_request(format!(
            "{field} must be a path with / separators"
        )));
    }
    for (index, segment) in value.split('/').enumerate() {
        let is_leading = index == 0 && value.starts_with('/');
        if segment == "." || segment == ".." || (segment.is_empty() && !is_leading) {
            return Err(bad_request(format!(
                "{field} must not be empty, contain . segments, or contain .. segments"
            )));
        }
    }
    Ok(())
}

pub(super) fn normalize_tags(values: Vec<String>) -> Vec<String> {
    let mut normalized = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for value in values {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            continue;
        }
        let key = trimmed.to_lowercase();
        if seen.insert(key) {
            normalized.push(trimmed.to_string());
        }
    }
    normalized
}

pub(super) fn is_http_url(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    lower
        .strip_prefix("http://")
        .or_else(|| lower.strip_prefix("https://"))
        .is_some_and(|rest| !rest.is_empty())
}

pub(super) fn is_iso8601_utc(value: &str) -> bool {
    let Some(date_time) = value.strip_suffix('Z') else {
        return false;
    };
    let (date, time_with_fraction) = match date_time.split_once('T') {
        Some(parts) => parts,
        None => return false,
    };
    let time = time_with_fraction
        .split_once('.')
        .map(|(time, fraction)| {
            if fraction.is_empty() || !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
                return "";
            }
            time
        })
        .unwrap_or(time_with_fraction);
    if time.is_empty() {
        return false;
    }

    let date_parts: Vec<&str> = date.split('-').collect();
    if date_parts.len() != 3 || date_parts[0].len() != 4 {
        return false;
    }
    let Ok(year) = date_parts[0].parse::<u32>() else {
        return false;
    };
    let Some(month) = parse_two_digits(date_parts[1]) else {
        return false;
    };
    let Some(day) = parse_two_digits(date_parts[2]) else {
        return false;
    };
    if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
        return false;
    }

    let time_parts: Vec<&str> = time.split(':').collect();
    if time_parts.len() != 3 {
        return false;
    }
    let Some(hour) = parse_two_digits(time_parts[0]) else {
        return false;
    };
    let Some(minute) = parse_two_digits(time_parts[1]) else {
        return false;
    };
    let Some(second) = parse_two_digits(time_parts[2]) else {
        return false;
    };
    hour <= 23 && minute <= 59 && second <= 59
}

fn parse_two_digits(value: &str) -> Option<u32> {
    if value.len() != 2 || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        _ => 0,
    }
}

pub(super) fn bad_request(message: impl Into<String>) -> AppError {
    AppError::BadRequest(message.into())
}
