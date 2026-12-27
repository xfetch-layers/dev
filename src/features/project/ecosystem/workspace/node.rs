use std::path::Path;

use serde_json::Value;

use super::expand::expand;
use super::model::{Member, Part};

pub(super) fn discover(root: &Path) -> Result<Option<Part>, String> {
    let path = root.join("package.json");
    if !path.is_file() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&path).map_err(|error| error.to_string())?;
    let root_json: Value =
        serde_json::from_str(&text).map_err(|error| format!("cannot parse package.json: {error}"))?;
    let patterns = workspace_patterns(&root_json);
    if patterns.is_empty() {
        return Ok(None);
    }
    let mut part = Part::new("node");
    for member in expand(root, &patterns, &["package.json"]) {
        let Ok(text) = std::fs::read_to_string(member.join("package.json")) else {
            continue;
        };
        let Ok(value) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        part.members.push(Member {
            path: relative(root, &member),
            name: value["name"].as_str().unwrap_or("?").to_string(),
            version: value["version"].as_str().unwrap_or("?").to_string(),
            ecosystem: "node",
        });
        collect_dependencies(&value, &mut part);
    }
    Ok(Some(part))
}

fn workspace_patterns(value: &Value) -> Vec<String> {
    let workspaces = &value["workspaces"];
    if let Some(items) = workspaces.as_array() {
        return items
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect();
    }
    workspaces["packages"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

fn collect_dependencies(value: &Value, part: &mut Part) {
    for table in [
        "dependencies",
        "devDependencies",
        "peerDependencies",
        "optionalDependencies",
    ] {
        let Some(entries) = value[table].as_object() else {
            continue;
        };
        for (name, version) in entries {
            if let Some(version) = version.as_str() {
                part.dependency(name, version);
            }
        }
    }
}

fn relative(root: &Path, path: &Path) -> String {
    super::super::paths::relative(root, path)
}
