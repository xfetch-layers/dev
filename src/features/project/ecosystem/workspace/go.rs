use std::path::Path;

use super::expand::expand;
use super::model::{Member, Part};

pub(super) fn discover(root: &Path) -> Result<Option<Part>, String> {
    let path = root.join("go.work");
    if !path.is_file() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&path).map_err(|error| error.to_string())?;
    let patterns = use_paths(&text);
    if patterns.is_empty() {
        return Ok(None);
    }
    let mut part = Part::new("go");
    for member in expand(root, &patterns, &["go.mod"]) {
        let Ok(text) = std::fs::read_to_string(member.join("go.mod")) else {
            continue;
        };
        let module = text
            .lines()
            .find_map(|line| line.trim().strip_prefix("module "))
            .map(str::trim)
            .unwrap_or("?")
            .to_string();
        let version = text
            .lines()
            .find_map(|line| line.trim().strip_prefix("go "))
            .map(str::trim)
            .unwrap_or("?")
            .to_string();
        part.members.push(Member {
            path: relative(root, &member),
            name: module,
            version,
            ecosystem: "go",
        });
        collect_dependencies(&text, &mut part);
    }
    Ok(Some(part))
}

fn use_paths(text: &str) -> Vec<String> {
    let mut paths = Vec::new();
    let mut in_block = false;
    for raw in text.lines() {
        let line = raw.split("//").next().unwrap_or("").trim();
        if line == "use (" {
            in_block = true;
            continue;
        }
        if in_block && line == ")" {
            in_block = false;
            continue;
        }
        if let Some(rest) = line.strip_prefix("use ") {
            paths.push(strip(rest.trim()));
        } else if in_block && !line.is_empty() {
            paths.push(strip(line));
        }
    }
    paths
}

fn collect_dependencies(text: &str, part: &mut Part) {
    let mut in_block = false;
    for raw in text.lines() {
        let line = raw.split("//").next().unwrap_or("").trim();
        if line == "require (" {
            in_block = true;
            continue;
        }
        if in_block && line == ")" {
            in_block = false;
            continue;
        }
        let entry = line
            .strip_prefix("require ")
            .or_else(|| in_block.then_some(line))
            .unwrap_or("");
        let mut fields = entry.split_whitespace();
        let name = fields.next().unwrap_or("");
        let version = fields.next().unwrap_or("");
        if !name.is_empty() && version.starts_with('v') {
            part.dependency(name, version);
        }
    }
}

fn strip(value: &str) -> String {
    value.trim_matches('"').bytes().map(char::from).collect()
}

fn relative(root: &Path, path: &Path) -> String {
    super::super::paths::relative(root, path)
}
