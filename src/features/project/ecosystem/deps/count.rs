use std::path::Path;

use serde_json::Value;

use crate::features::util;

pub(super) fn toml_package_count(path: &Path) -> Option<u64> {
    let text = std::fs::read_to_string(path).ok()?;
    let value = util::parse_toml(&text)?;
    value
        .get("package")
        .and_then(toml::Value::as_array)
        .map(|packages| packages.len() as u64)
}

pub(super) fn json_package_count(path: &Path) -> Option<u64> {
    let text = std::fs::read_to_string(path).ok()?;
    let value = serde_json::from_str::<Value>(&text).ok()?;
    if let Some(packages) = value.get("packages").and_then(Value::as_object) {
        return Some(packages.len() as u64);
    }
    if let Some(packages) = value.get("dependencies").and_then(Value::as_object) {
        return Some(packages.len() as u64);
    }
    let dev = value
        .get("packages-dev")
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(0);
    let prod = value
        .get("packages")
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(0);
    Some((dev + prod) as u64)
}

pub(super) fn line_count(path: &Path, predicate: impl Fn(&str) -> bool) -> u64 {
    std::fs::read_to_string(path)
        .map(|text| text.lines().filter(|line| predicate(line)).count() as u64)
        .unwrap_or(0)
}

pub(super) fn non_comment_lines(path: &Path) -> u64 {
    std::fs::read_to_string(path)
        .map(|text| {
            text.lines()
                .map(str::trim)
                .filter(|line| !line.is_empty() && !line.starts_with('#'))
                .count() as u64
        })
        .unwrap_or(0)
}

pub(super) fn non_empty_lines(path: &Path) -> u64 {
    std::fs::read_to_string(path)
        .map(|text| {
            text.lines()
                .filter(|line| !line.trim().is_empty())
                .count() as u64
        })
        .unwrap_or(0)
}
