use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::features::FeatureResult;
use crate::features::util;

use super::health;

pub(crate) fn container(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let (json_output, help) = parse_json(args, container_help)?;
    if help {
        return Ok(FeatureResult::ok(container_help()));
    }
    let root = super::root(cwd)?;
    let dockerfiles = discover_dockerfiles(&root);
    let mut parsed = Vec::new();
    for path in &dockerfiles {
        let (stages, base_images, expose, user, has_cmd) = parse_dockerfile(path);
        parsed.push(json!({
            "path": relative(&root, path),
            "stages": stages,
            "base_images": base_images,
            "expose": expose,
            "user": user,
            "has_cmd": has_cmd,
        }));
    }
    let compose: Vec<String> = ["docker-compose.yml", "docker-compose.yaml", "compose.yml", "compose.yaml"]
        .iter()
        .filter(|name| root.join(name).is_file())
        .map(|name| (*name).to_string())
        .collect();
    let devcontainer = root.join(".devcontainer/devcontainer.json").is_file()
        || root.join("devcontainer.json").is_file();
    let dockerignore = root.join(".dockerignore").is_file();

    let value = json!({
        "dockerfiles": parsed,
        "compose": compose,
        "devcontainer": devcontainer,
        "dockerignore": dockerignore,
    });
    let output = if json_output {
        crate::features::to_json(&value)?
    } else if parsed.is_empty() && compose.is_empty() {
        "no container configuration found".to_string()
    } else {
        let mut text = String::new();
        for entry in &parsed {
            text.push_str(&format!(
                "Dockerfile {}: {} stage(s), base {} , cmd {}\n",
                entry["path"].as_str().unwrap_or(""),
                entry["stages"].as_u64().unwrap_or(0),
                entry["base_images"].as_array().map(|images| images.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")).unwrap_or_default(),
                if entry["has_cmd"].as_bool().unwrap_or(false) { "yes" } else { "no" }
            ));
        }
        if !compose.is_empty() {
            text.push_str(&format!("compose: {}\n", compose.join(", ")));
        }
        text.push_str(&format!(
            ".dockerignore: {}\ndevcontainer: {}\n",
            if dockerignore { "yes" } else { "no" },
            if devcontainer { "yes" } else { "no" }
        ));
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}

pub(crate) fn workspace(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let (json_output, help) = parse_json(args, workspace_help)?;
    if help {
        return Ok(FeatureResult::ok(workspace_help()));
    }
    let root = super::root(cwd)?;
    let manifest = root.join("Cargo.toml");
    let text = match std::fs::read_to_string(&manifest) {
        Ok(text) => text,
        Err(_) => {
            return Ok(FeatureResult::ok(
                if json_output {
                    crate::features::to_json(&json!({ "is_workspace": false }))?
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
            crate::features::to_json(&output)?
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
        crate::features::to_json(&output_value)?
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

pub(crate) fn deps(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let (json_output, help) = parse_json(args, deps_help)?;
    if help {
        return Ok(FeatureResult::ok(deps_help()));
    }
    let root = super::root(cwd)?;
    let mut managers = Vec::new();
    let mut add = |name: &str, file: &str, entries: Option<u64>| {
        if root.join(file).is_file() {
            managers.push(json!({ "manager": name, "file": file, "entries": entries }));
        }
    };
    add("cargo", "Cargo.lock", toml_package_count(&root.join("Cargo.lock")));
    add("npm", "package-lock.json", json_package_count(&root.join("package-lock.json")));
    add("pnpm", "pnpm-lock.yaml", Some(line_count(&root.join("pnpm-lock.yaml"), |line| line.starts_with("  /") || line.starts_with("  '"))));
    add("yarn", "yarn.lock", Some(line_count(&root.join("yarn.lock"), |line| !line.starts_with(' ') && line.trim_end().ends_with(':'))));
    add("poetry", "poetry.lock", Some(line_count(&root.join("poetry.lock"), |line| line == "[[package]]")));
    add("uv", "uv.lock", Some(line_count(&root.join("uv.lock"), |line| line == "[[package]]")));
    add("pip", "requirements.txt", Some(non_comment_lines(&root.join("requirements.txt"))));
    add("go", "go.sum", Some(non_empty_lines(&root.join("go.sum"))));
    add("bundler", "Gemfile.lock", None);
    add("composer", "composer.lock", json_package_count(&root.join("composer.lock")));
    let mixed = managers.len() > 1;

    let value = json!({ "managers": managers, "mixed": mixed });
    let output = if json_output {
        crate::features::to_json(&value)?
    } else if managers.is_empty() {
        "no lockfiles found".to_string()
    } else {
        let mut text = String::new();
        for manager in &managers {
            text.push_str(&format!(
                "{:<8} {:<20} {}\n",
                manager["manager"].as_str().unwrap_or(""),
                manager["file"].as_str().unwrap_or(""),
                manager["entries"]
                    .as_u64()
                    .map(|entries| entries.to_string())
                    .unwrap_or_else(|| "?".to_string())
            ));
        }
        if mixed {
            text.push_str("\nwarning: multiple ecosystems with lockfiles");
        }
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}

pub(crate) fn ci(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let (json_output, help) = parse_json(args, ci_help)?;
    if help {
        return Ok(FeatureResult::ok(ci_help()));
    }
    let root = super::root(cwd)?;
    let files = health::ci_files(&root);
    let mut workflows = Vec::new();
    for file in &files {
        if !file.starts_with(".github/workflows/") {
            continue;
        }
        let path = root.join(file);
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let name = text
            .lines()
            .find_map(|line| line.trim().strip_prefix("name:"))
            .map(|value| value.trim().trim_matches('"').to_string());
        let triggers = parse_triggers(&text);
        workflows.push(json!({ "path": file, "name": name, "triggers": triggers }));
    }
    let value = json!({ "files": files, "workflows": workflows });
    let output = if json_output {
        crate::features::to_json(&value)?
    } else if files.is_empty() {
        "no CI configuration found".to_string()
    } else {
        let mut text = format!("CI configs: {}\n", files.len());
        for file in &files {
            text.push_str(file);
            text.push('\n');
        }
        for workflow in &workflows {
            if let Some(name) = workflow["name"].as_str() {
                let triggers = workflow["triggers"]
                    .as_array()
                    .map(|values| values.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", "))
                    .unwrap_or_default();
                text.push_str(&format!(
                    "  {} -> {name} [{triggers}]\n",
                    workflow["path"].as_str().unwrap_or("")
                ));
            }
        }
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}

fn parse_json(args: &[String], help: fn() -> String) -> Result<(bool, bool), String> {
    let mut json_output = false;
    let mut help_requested = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => help_requested = true,
            other => return Err(format!("unknown argument '{other}'\n\n{}", help())),
        }
    }
    Ok((json_output, help_requested))
}

fn discover_dockerfiles(root: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .map(|name| name.starts_with("Dockerfile") || name.ends_with(".Dockerfile"))
                    .unwrap_or(false)
        })
        .collect();
    files.sort();
    files
}

fn parse_dockerfile(path: &Path) -> (u64, Vec<String>, Vec<String>, Option<String>, bool) {
    let Ok(text) = std::fs::read_to_string(path) else {
        return (0, Vec::new(), Vec::new(), None, false);
    };
    let mut stages = 0u64;
    let mut base_images = Vec::new();
    let mut expose = Vec::new();
    let mut user = None;
    let mut has_cmd = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        match parts.next().map(str::to_ascii_uppercase).as_deref() {
            Some("FROM") => {
                stages += 1;
                if let Some(image) = parts.next() {
                    base_images.push(image.to_string());
                }
            }
            Some("EXPOSE") => expose.extend(parts.map(str::to_string)),
            Some("USER") => user = parts.next().map(str::to_string),
            Some("CMD") | Some("ENTRYPOINT") => has_cmd = true,
            _ => {}
        }
    }
    (stages, base_images, expose, user, has_cmd)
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

fn toml_package_count(path: &Path) -> Option<u64> {
    let text = std::fs::read_to_string(path).ok()?;
    let value = util::parse_toml(&text)?;
    value
        .get("package")
        .and_then(toml::Value::as_array)
        .map(|packages| packages.len() as u64)
}

fn json_package_count(path: &Path) -> Option<u64> {
    let text = std::fs::read_to_string(path).ok()?;
    let value = serde_json::from_str::<Value>(&text).ok()?;
    if let Some(packages) = value.get("packages").and_then(Value::as_object) {
        return Some(packages.len() as u64);
    }
    if let Some(packages) = value.get("dependencies").and_then(Value::as_object) {
        return Some(packages.len() as u64);
    }
    let dev = value.get("packages-dev").and_then(Value::as_array).map(Vec::len).unwrap_or(0);
    let prod = value.get("packages").and_then(Value::as_array).map(Vec::len).unwrap_or(0);
    Some((dev + prod) as u64)
}

fn line_count(path: &Path, predicate: impl Fn(&str) -> bool) -> u64 {
    std::fs::read_to_string(path)
        .map(|text| text.lines().filter(|line| predicate(line)).count() as u64)
        .unwrap_or(0)
}

fn non_comment_lines(path: &Path) -> u64 {
    std::fs::read_to_string(path)
        .map(|text| {
            text.lines()
                .map(str::trim)
                .filter(|line| !line.is_empty() && !line.starts_with('#'))
                .count() as u64
        })
        .unwrap_or(0)
}

fn non_empty_lines(path: &Path) -> u64 {
    std::fs::read_to_string(path)
        .map(|text| text.lines().filter(|line| !line.trim().is_empty()).count() as u64)
        .unwrap_or(0)
}

fn parse_triggers(text: &str) -> Vec<String> {
    let mut triggers = Vec::new();
    let mut in_on = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("on:") {
            in_on = true;
            let inline = trimmed.trim_start_matches("on:").trim();
            if !inline.is_empty() {
                triggers.push(inline.trim_matches(|c| c == '[' || c == ']').to_string());
                in_on = false;
            }
            continue;
        }
        if in_on {
            if line.starts_with("  ") && !line.trim_start().starts_with('-') {
                let key = line.trim().trim_end_matches(':');
                if !key.is_empty() && !key.contains(' ') {
                    triggers.push(key.to_string());
                }
            } else if !line.starts_with(' ') && !trimmed.is_empty() {
                in_on = false;
            }
        }
    }
    triggers
}

fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
        .replace('\\', "/")
}

fn container_help() -> String {
    "Usage: xfetch dev project container [--json]\n\nDetect Dockerfiles, Compose and devcontainer configuration.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

fn workspace_help() -> String {
    "Usage: xfetch dev project workspace [--json]\n\nList Cargo workspace members and duplicate dependency versions.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

fn deps_help() -> String {
    "Usage: xfetch dev project deps [--json]\n\nSummarise lockfiles and manifests.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

fn ci_help() -> String {
    "Usage: xfetch dev project ci [--json]\n\nDetect CI configuration and GitHub workflow triggers.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_workflow_triggers() {
        let text = "name: CI\non:\n  push:\n  pull_request:\n  workflow_dispatch:\njobs:\n";
        assert_eq!(
            parse_triggers(text),
            vec!["push", "pull_request", "workflow_dispatch"]
        );
    }

    #[test]
    fn parses_dockerfile_stages() {
        let dir = std::env::temp_dir().join(format!("xfetch-dev-eco-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("Dockerfile");
        std::fs::write(&path, "FROM rust:1 AS build\nFROM debian\nEXPOSE 8080\nCMD [\"x\"]\n").unwrap();
        let (stages, images, expose, user, has_cmd) = parse_dockerfile(&path);
        assert_eq!(stages, 2);
        assert_eq!(images, vec!["rust:1", "debian"]);
        assert_eq!(expose, vec!["8080"]);
        assert!(user.is_none());
        assert!(has_cmd);
        let _ = std::fs::remove_dir_all(dir);
    }
}
