use std::path::Path;

use toml::Value;

use crate::features::util;

use super::expand::expand;
use super::model::{Member, Part};
use super::python_deps;
use super::python_workspace;

pub(super) fn discover(root: &Path) -> Result<Option<Part>, String> {
    let path = root.join("pyproject.toml");
    if !path.is_file() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&path).map_err(|error| error.to_string())?;
    let value = util::parse_toml(&text).ok_or_else(|| "cannot parse pyproject.toml".to_string())?;
    let patterns = python_workspace::patterns(&value);
    if patterns.is_empty() {
        return Ok(None);
    }
    let mut part = Part::new("python");
    for member in expand(root, &patterns, &["pyproject.toml"]) {
        let Ok(text) = std::fs::read_to_string(member.join("pyproject.toml")) else {
            continue;
        };
        let Some(manifest) = util::parse_toml(&text) else {
            continue;
        };
        let (name, version) = member_info(&manifest);
        part.members.push(Member {
            path: relative(root, &member),
            name,
            version,
            ecosystem: "python",
        });
        python_deps::collect(&manifest, &mut part);
    }
    Ok(Some(part))
}

fn member_info(manifest: &Value) -> (String, String) {
    let project = manifest.get("project");
    let poetry = manifest.get("tool").and_then(|tool| tool.get("poetry"));
    let name = project
        .and_then(|value| value.get("name"))
        .and_then(Value::as_str)
        .or_else(|| poetry.and_then(|value| value.get("name")).and_then(Value::as_str))
        .unwrap_or("?");
    let version = project
        .and_then(|value| value.get("version"))
        .and_then(Value::as_str)
        .or_else(|| poetry.and_then(|value| value.get("version")).and_then(Value::as_str))
        .unwrap_or("?");
    (name.to_string(), version.to_string())
}

fn relative(root: &Path, path: &Path) -> String {
    super::super::paths::relative(root, path)
}
