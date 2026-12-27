use std::path::Path;

use serde_json::{Value, json};

pub(super) fn check_cargo(_file: &Path, path: &str, text: &str) -> Value {
    let parsed = match toml::from_str::<toml::Value>(text) {
        Ok(value) => value,
        Err(error) => {
            return json!({
                "path": path,
                "kind": "cargo",
                "valid": false,
                "version": null,
                "errors": [format!("invalid TOML: {error}")],
            });
        }
    };
    let mut errors = Vec::new();
    let mut version = None;
    if let Some(package) = parsed.get("package") {
        if package.get("name").and_then(toml::Value::as_str).is_none() {
            errors.push("package.name is missing or not a string".to_string());
        }
        match package.get("version").and_then(toml::Value::as_str) {
            Some(value) => {
                version = Some(value.to_string());
                if !reviewers::semver::is_valid(value) {
                    errors.push(format!("package.version '{value}' is not valid semver"));
                }
            }
            None if package.get("version").is_some() => {
                errors.push("package.version must be a string".to_string());
            }
            None => errors.push("package.version is missing".to_string()),
        }
    }
    json!({
        "path": path,
        "kind": "cargo",
        "valid": errors.is_empty(),
        "version": version,
        "errors": errors,
    })
}
