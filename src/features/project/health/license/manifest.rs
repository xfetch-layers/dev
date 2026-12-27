use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::features::util;

pub(super) fn manifest_license(root: &Path) -> Option<String> {
    if let Ok(text) = fs::read_to_string(root.join("Cargo.toml"))
        && let Some(value) = util::parse_toml(&text)
        && let Some(license) = value
            .get("package")
            .and_then(|package| package.get("license"))
            .and_then(toml::Value::as_str)
    {
        return Some(license.to_string());
    }
    if let Ok(text) = fs::read_to_string(root.join("package.json"))
        && let Ok(value) = serde_json::from_str::<Value>(&text)
        && let Some(license) = value.get("license").and_then(Value::as_str)
    {
        return Some(license.to_string());
    }
    None
}

pub(super) fn license_matches(detected: &str, manifest: &str) -> bool {
    let detected = detected.to_ascii_lowercase();
    let manifest = manifest.to_ascii_lowercase();
    let token = manifest
        .split(|c: char| !c.is_ascii_alphanumeric())
        .find(|part| part.len() > 2);
    match token {
        Some(token) => detected.contains(token),
        None => false,
    }
}
