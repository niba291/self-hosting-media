use serde_json::Value;

use crate::core::error::AppError;
use crate::modules::media::shared::bad_request;

pub(super) fn required_number(
    object: &serde_json::Map<String, Value>,
    name: &str,
) -> Result<f64, AppError> {
    match object.get(name) {
        Some(Value::Number(number)) => number
            .as_f64()
            .filter(|value| value.is_finite())
            .ok_or_else(|| bad_request(format!("{name} must be a finite number"))),
        Some(_) => Err(bad_request(format!("{name} must be a number"))),
        None => Err(bad_request(format!("{name} is required"))),
    }
}

pub(super) fn optional_status(
    object: &serde_json::Map<String, Value>,
) -> Result<Option<String>, AppError> {
    match object.get("status") {
        None => Ok(None),
        Some(Value::String(value)) => match value.trim() {
            "none" | "watching" | "watched" | "dropped" => Ok(Some(value.trim().to_string())),
            other => Err(bad_request(format!("invalid status {other:?}"))),
        },
        Some(_) => Err(bad_request("status must be a string")),
    }
}

pub(super) fn optional_favorite(
    object: &serde_json::Map<String, Value>,
) -> Result<Option<bool>, AppError> {
    match object.get("favorite") {
        None => Ok(None),
        Some(Value::Bool(value)) => Ok(Some(*value)),
        Some(_) => Err(bad_request("favorite must be a boolean")),
    }
}
