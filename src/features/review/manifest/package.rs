use std::path::Path;

use serde_json::{Value, json};

pub(super) fn check_package(_file: &Path, path: &str, text: &str) -> Value {
    let parsed = match serde_json::from_str::<Value>(text) {
        Ok(value) => value,
        Err(error) => {
            return json!({
                "path": path,
                "kind": "npm",
                "valid": false,
                "version": null,
                "errors": [format!("invalid JSON: {error}")],
            });
        }
    };
    let mut errors = Vec::new();
    let mut version = None;
    if parsed.get("name").and_then(Value::as_str).is_none() {
        errors.push("name is missing or not a string".to_string());
    }
    match parsed.get("version") {
        Some(Value::String(value)) => {
            if !reviewers::semver::is_valid(value) {
                errors.push(format!("version '{value}' is not valid semver"));
            }
            version = Some(value.clone());
        }
        Some(_) => errors.push("version must be a string".to_string()),
        None => errors.push("version is missing".to_string()),
    }
    json!({
        "path": path,
        "kind": "npm",
        "valid": errors.is_empty(),
        "version": version,
        "errors": errors,
    })
}
