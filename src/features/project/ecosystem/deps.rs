use std::path::Path;

use serde_json::{Value, json};

use crate::features::FeatureResult;
use crate::features::project::root as project_root;
use crate::features::to_json;
use crate::features::util;

use super::args::parse_json;

pub(crate) fn deps(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let (json_output, help) = parse_json(args, deps_help)?;
    if help {
        return Ok(FeatureResult::ok(deps_help()));
    }
    let root = project_root(cwd)?;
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
        to_json(&value)?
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

fn deps_help() -> String {
    "Usage: xfetch dev project deps [--json]\n\nSummarise lockfiles and manifests.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
