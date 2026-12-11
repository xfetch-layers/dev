use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::features::FeatureResult;
use crate::features::project::root as project_root;
use crate::features::to_json;
use crate::features::util;

use super::args::parse_json;
use super::paths::relative;

pub(crate) fn workspace(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let (json_output, help) = parse_json(args, workspace_help)?;
    if help {
        return Ok(FeatureResult::ok(workspace_help()));
    }
    let root = project_root(cwd)?;
    let manifest = root.join("Cargo.toml");
    let text = match std::fs::read_to_string(&manifest) {
        Ok(text) => text,
        Err(_) => {
            return Ok(FeatureResult::ok(
                if json_output {
                    to_json(&json!({ "is_workspace": false }))?
                } else {
                    "not a Cargo workspace (no Cargo.toml)".to_string()
                },
            ));
        }
    };
    let Some(value) = util::parse_toml(&text) else {
        return Err("cannot parse Cargo.toml".to_string());
    };
    let members = value
        .get("workspace")
        .and_then(|workspace| workspace.get("members"))
        .and_then(toml::Value::as_array);
    let Some(members) = members else {
        let output = json!({ "is_workspace": false, "members": [], "duplicate_versions": [] });
        return Ok(FeatureResult::ok(if json_output {
            to_json(&output)?
        } else {
            "not a Cargo workspace".to_string()
        }));
    };

    let paths = expand_members(
        &root,
        members.iter().filter_map(toml::Value::as_str).collect(),
    );
    let mut member_entries = Vec::new();
    for path in &paths {
        let manifest = path.join("Cargo.toml");
        let Ok(text) = std::fs::read_to_string(&manifest) else {
            continue;
        };
        let Some(value) = util::parse_toml(&text) else {
            continue;
        };
        let name = value
            .get("package")
            .and_then(|package| package.get("name"))
            .and_then(toml::Value::as_str)
            .unwrap_or("?");
        let version = value
            .get("package")
            .and_then(|package| package.get("version"))
            .and_then(toml::Value::as_str)
            .unwrap_or("?");
        member_entries.push(json!({
            "path": relative(&root, path),
            "name": name,
            "version": version,
        }));
    }

    let duplicates = duplicate_versions(&root.join("Cargo.lock"));
    let output_value = json!({
        "is_workspace": true,
        "members": member_entries,
        "duplicate_versions": duplicates,
    });
    let output = if json_output {
        to_json(&output_value)?
    } else {
        let mut text = format!("workspace members: {}\n", member_entries.len());
        for member in &member_entries {
            let label = format!(
                "{} {}",
                member["name"].as_str().unwrap_or(""),
                member["version"].as_str().unwrap_or("")
            );
            text.push_str(&format!(
                "  {} ({label})\n",
                member["path"].as_str().unwrap_or("")
            ));
        }
        if duplicates.is_empty() {
            text.push_str("no duplicate dependency versions");
        } else {
            text.push_str("duplicate dependency versions:\n");
            for entry in &duplicates {
                text.push_str(&format!(
                    "  {}: {}\n",
                    entry["name"].as_str().unwrap_or(""),
                    entry["versions"]
                        .as_array()
                        .map(|versions| versions.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", "))
                        .unwrap_or_default()
                ));
            }
            text.truncate(text.trim_end().len());
        }
        text
    };
    Ok(FeatureResult::ok(output))
}

fn expand_members(root: &Path, members: Vec<&str>) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for member in members {
        if let Some(prefix) = member.strip_suffix("/*") {
            let dir = root.join(prefix);
            if let Ok(entries) = std::fs::read_dir(&dir) {
                let mut children: Vec<PathBuf> = entries
                    .flatten()
                    .map(|entry| entry.path())
                    .filter(|path| path.join("Cargo.toml").is_file())
                    .collect();
                children.sort();
                paths.extend(children);
            }
        } else {
            let path = root.join(member);
            if path.join("Cargo.toml").is_file() {
                paths.push(path);
            }
        }
    }
    paths
}

fn duplicate_versions(lock: &Path) -> Vec<Value> {
    let Ok(text) = std::fs::read_to_string(lock) else {
        return Vec::new();
    };
    let Some(value) = util::parse_toml(&text) else {
        return Vec::new();
    };
    let Some(packages) = value.get("package").and_then(toml::Value::as_array) else {
        return Vec::new();
    };
    let mut versions: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for package in packages {
        let name = package.get("name").and_then(toml::Value::as_str);
        let version = package.get("version").and_then(toml::Value::as_str);
        if let (Some(name), Some(version)) = (name, version) {
            versions
                .entry(name.to_string())
                .or_default()
                .push(version.to_string());
        }
    }
    versions
        .into_iter()
        .filter(|(_, versions)| versions.len() > 1)
        .map(|(name, mut versions)| {
            versions.sort();
            versions.dedup();
            json!({ "name": name, "versions": versions })
        })
        .collect()
}

fn workspace_help() -> String {
    "Usage: xfetch dev project workspace [--json]\n\nList Cargo workspace members and duplicate dependency versions.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
