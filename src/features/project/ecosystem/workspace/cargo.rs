use std::path::Path;

use crate::features::util;

use super::expand::expand;
use super::model::{Member, Part};

pub(super) fn discover(root: &Path) -> Result<Option<Part>, String> {
    let path = root.join("Cargo.toml");
    if !path.is_file() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&path).map_err(|error| error.to_string())?;
    let value = util::parse_toml(&text).ok_or_else(|| "cannot parse Cargo.toml".to_string())?;
    let patterns: Vec<String> = value
        .get("workspace")
        .and_then(|workspace| workspace.get("members"))
        .and_then(toml::Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(toml::Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    if patterns.is_empty() {
        return Ok(None);
    }
    let mut part = Part::new("cargo");
    for member in expand(root, &patterns, &["Cargo.toml"]) {
        let Some(manifest) = read_manifest(&member.join("Cargo.toml")) else {
            continue;
        };
        let name = manifest
            .get("package")
            .and_then(|package| package.get("name"))
            .and_then(toml::Value::as_str)
            .unwrap_or("?");
        let version = manifest
            .get("package")
            .and_then(|package| package.get("version"))
            .and_then(toml::Value::as_str)
            .unwrap_or("?");
        part.members.push(Member {
            path: relative(root, &member),
            name: name.to_string(),
            version: version.to_string(),
            ecosystem: "cargo",
        });
        collect_dependencies(&manifest, &mut part);
    }
    Ok(Some(part))
}

fn read_manifest(path: &Path) -> Option<toml::Value> {
    util::parse_toml(&std::fs::read_to_string(path).ok()?)
}

fn collect_dependencies(manifest: &toml::Value, part: &mut Part) {
    for table in ["dependencies", "dev-dependencies", "build-dependencies"] {
        let Some(entries) = manifest.get(table).and_then(toml::Value::as_table) else {
            continue;
        };
        for (name, value) in entries {
            let version = value
                .as_str()
                .or_else(|| value.get("version").and_then(toml::Value::as_str));
            if let Some(version) = version {
                part.dependency(name, version);
            }
        }
    }
}

fn relative(root: &Path, path: &Path) -> String {
    super::super::paths::relative(root, path)
}
