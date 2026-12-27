use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::features::util;

pub(super) fn duplicate_versions(lock: &Path) -> Vec<(String, Vec<String>)> {
    let Ok(text) = std::fs::read_to_string(lock) else {
        return Vec::new();
    };
    let Some(value) = util::parse_toml(&text) else {
        return Vec::new();
    };
    let Some(packages) = value.get("package").and_then(toml::Value::as_array) else {
        return Vec::new();
    };
    let mut versions: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for package in packages {
        let name = package.get("name").and_then(toml::Value::as_str);
        let version = package.get("version").and_then(toml::Value::as_str);
        if let (Some(name), Some(version)) = (name, version) {
            versions
                .entry(name.to_string())
                .or_default()
                .insert(version.to_string());
        }
    }
    versions
        .into_iter()
        .filter(|(_, versions)| versions.len() > 1)
        .map(|(name, versions)| (name, versions.into_iter().collect()))
        .collect()
}
