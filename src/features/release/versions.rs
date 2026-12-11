use std::path::Path;

use serde_json::Value;

use crate::features::util;

pub(super) fn cargo_version(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let value = util::parse_toml(&text)?;
    value
        .get("package")
        .and_then(|package| package.get("version"))
        .and_then(toml::Value::as_str)
        .map(str::to_string)
}

pub(super) fn manifest_version(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let value = serde_json::from_str::<Value>(&text).ok()?;
    value
        .get("version")
        .and_then(Value::as_str)
        .map(str::to_string)
}

pub(super) fn index_version(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let value = serde_json::from_str::<Value>(&text).ok()?;
    value
        .get("entries")
        .and_then(Value::as_array)
        .and_then(|entries| entries.first())
        .and_then(|entry| entry.get("version"))
        .and_then(Value::as_str)
        .map(str::to_string)
}

pub(super) fn changelog_mentions(path: &Path, version: &str) -> bool {
    std::fs::read_to_string(path)
        .map(|text| text.contains(version))
        .unwrap_or(false)
}

pub(super) fn git_clean(cwd: Option<&str>) -> Option<bool> {
    let captured = util::run("git", &["status", "--porcelain"], cwd).ok()?;
    if !captured.success {
        return None;
    }
    Some(captured.stdout.trim().is_empty())
}

pub(super) fn tag_exists(cwd: Option<&str>, version: &str) -> bool {
    for tag in [format!("v{version}"), version.to_string()] {
        if let Ok(captured) = util::run("git", &["tag", "-l", &tag], cwd)
            && captured.success
            && !captured.stdout.trim().is_empty()
        {
            return true;
        }
    }
    false
}
