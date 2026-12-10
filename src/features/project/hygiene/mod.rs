use std::cmp::Reverse;
use std::path::{Path, PathBuf};

use serde_json::json;

use crate::features::FeatureResult;
use crate::features::util;

const SKIP_DIRS: &[&str] = &[
    ".git",
    "target",
    "node_modules",
    ".venv",
    "venv",
    "dist",
    "build",
    ".next",
    ".cache",
    "vendor",
    ".tox",
    ".mypy_cache",
    ".pytest_cache",
    "__pycache__",
];

const MAX_WALK_FILES: usize = 50_000;
const MAX_WALK_DEPTH: usize = 24;
const MAX_TEXT_FILE: u64 = 1024 * 1024;
const MAX_TODO_MATCHES: usize = 500;

pub(crate) fn gitignore(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let (json_output, help) = parse_json(args, gitignore_help)?;
    if help {
        return Ok(FeatureResult::ok(gitignore_help()));
    }
    let root = super::root(cwd)?;
    let project = super::detect::detect(&root);
    let path = root.join(".gitignore");
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let patterns: Vec<String> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_string)
        .collect();

    let mut expected: Vec<(String, &str)> = vec![
        (".DS_Store".to_string(), "macOS"),
        ("*.log".to_string(), "generic"),
    ];
    for language in &project.languages {
        match language.as_str() {
            "Rust" => expected.push(("/target".to_string(), "Rust")),
            "JavaScript/TypeScript" | "TypeScript" => {
                expected.push(("node_modules".to_string(), "Node"));
                expected.push((".env".to_string(), "Node"));
            }
            "Python" => {
                expected.push(("__pycache__".to_string(), "Python"));
                expected.push((".venv".to_string(), "Python"));
                expected.push(("*.pyc".to_string(), "Python"));
            }
            "Java" | "Java/Kotlin" | "Kotlin" => {
                expected.push(("build/".to_string(), "JVM"));
                expected.push((".gradle/".to_string(), "JVM"));
            }
            "Go" => expected.push(("*.test".to_string(), "Go")),
            _ => {}
        }
    }
    let missing: Vec<String> = expected
        .iter()
        .filter(|(pattern, _)| !patterns.iter().any(|entry| entry == pattern))
        .map(|(pattern, _)| pattern.clone())
        .collect();

    let value = json!({
        "present": path.is_file(),
        "patterns": patterns.len(),
        "suggested": expected.iter().map(|(pattern, ecosystem)| json!({ "pattern": pattern, "ecosystem": ecosystem, "present": !missing.contains(pattern) })).collect::<Vec<_>>(),
        "missing": missing,
    });
    let output = if json_output {
        crate::features::to_json(&value)?
    } else {
        let mut text = format!(
            ".gitignore: {}\npatterns: {}\n",
            if path.is_file() { "present" } else { "missing" },
            patterns.len()
        );
        if missing.is_empty() {
            text.push_str("all suggested patterns are present");
        } else {
            text.push_str("suggested additions:\n");
            for pattern in &missing {
                text.push_str(&format!("  {pattern}\n"));
            }
            text.truncate(text.trim_end().len());
        }
        text
    };
    Ok(FeatureResult::ok(output))
}

pub(crate) fn todo(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let (json_output, help) = parse_json(args, todo_help)?;
    if help {
        return Ok(FeatureResult::ok(todo_help()));
    }
    let root = super::root(cwd)?;
    let files = walk(&root, MAX_WALK_FILES, MAX_WALK_DEPTH);
    let mut matches = Vec::new();
    for file in &files {
        if matches.len() >= MAX_TODO_MATCHES {
            break;
        }
        let Ok(metadata) = std::fs::metadata(file) else {
            continue;
        };
        if metadata.len() > MAX_TEXT_FILE {
            continue;
        }
        let Ok(bytes) = std::fs::read(file) else {
            continue;
        };
        if bytes[..bytes.len().min(4096)].contains(&0) {
            continue;
        }
        let Ok(text) = String::from_utf8(bytes) else {
            continue;
        };
        let relative = relative_path(&root, file);
        for (index, line) in text.lines().enumerate() {
            if let Some(kind) = marker(line) {
                let comment = util::truncate(line.trim(), 200);
                matches.push(json!({
                    "file": relative,
                    "line": index + 1,
                    "marker": kind,
                    "text": comment,
                }));
                if matches.len() >= MAX_TODO_MATCHES {
                    break;
                }
            }
        }
    }

    let value = json!({
        "scanned": files.len(),
        "matches": matches.len(),
        "items": matches,
    });
    let output = if json_output {
        crate::features::to_json(&value)?
    } else if matches.is_empty() {
        format!("no TODO/FIXME/HACK/XXX markers ({} files scanned)", files.len())
    } else {
        let mut text = format!(
            "{} marker(s) in {} files\n\n",
            matches.len(),
            files.len()
        );
        for item in &matches {
            text.push_str(&format!(
                "{}:{}: [{}] {}\n",
                item["file"].as_str().unwrap_or(""),
                item["line"].as_u64().unwrap_or(0),
                item["marker"].as_str().unwrap_or(""),
                item["text"].as_str().unwrap_or("")
            ));
        }
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}

pub(crate) fn size(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut limit = 15usize;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(size_help())),
            "--limit" => {
                index += 1;
                limit = args
                    .get(index)
                    .and_then(|value| value.parse().ok())
                    .ok_or_else(|| format!("--limit needs a number\n\n{}", size_help()))?;
            }
            value if value.starts_with("--limit=") => {
                limit = value["--limit=".len()..]
                    .parse()
                    .map_err(|_| format!("invalid --limit\n\n{}", size_help()))?;
            }
            value => return Err(format!("unknown argument '{value}'\n\n{}", size_help())),
        }
        index += 1;
    }

    let root = super::root(cwd)?;
    let files = walk(&root, MAX_WALK_FILES, MAX_WALK_DEPTH);
    let mut total = 0u64;
    let mut entries: Vec<(String, u64)> = Vec::new();
    let mut dirs: std::collections::BTreeMap<String, u64> = std::collections::BTreeMap::new();
    for file in &files {
        let Ok(metadata) = std::fs::metadata(file) else {
            continue;
        };
        let size = metadata.len();
        total += size;
        let relative = relative_path(&root, file);
        let top = relative.split('/').next().unwrap_or("").to_string();
        *dirs.entry(top).or_insert(0) += size;
        entries.push((relative, size));
    }
    entries.sort_by_key(|(_, size)| Reverse(*size));
    entries.truncate(limit);
    let mut dirs: Vec<(String, u64)> = dirs.into_iter().collect();
    dirs.sort_by_key(|(_, size)| Reverse(*size));
    dirs.truncate(limit);

    let value = json!({
        "files": files.len(),
        "total_bytes": total,
        "top_files": entries.iter().map(|(path, size)| json!({ "path": path, "size_bytes": size })).collect::<Vec<_>>(),
        "top_dirs": dirs.iter().map(|(path, size)| json!({ "path": path, "size_bytes": size })).collect::<Vec<_>>(),
    });
    let output = if json_output {
        crate::features::to_json(&value)?
    } else {
        let mut text = format!(
            "files: {}  total: {}\n\nlargest files:\n",
            files.len(),
            human_bytes(total)
        );
        for (path, size) in &entries {
            text.push_str(&format!("{:>10}  {path}\n", human_bytes(*size)));
        }
        text.push_str("\nlargest directories:\n");
        for (path, size) in &dirs {
            text.push_str(&format!("{:>10}  {path}\n", human_bytes(*size)));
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

fn walk(root: &Path, max_files: usize, max_depth: usize) -> Vec<PathBuf> {
    let mut files = Vec::new();
    walk_inner(root, 0, max_depth, max_files, &mut files);
    files
}

fn walk_inner(dir: &Path, depth: usize, max_depth: usize, max_files: usize, files: &mut Vec<PathBuf>) {
    if depth > max_depth || files.len() >= max_files {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if files.len() >= max_files {
            return;
        }
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            continue;
        }
        if file_type.is_dir() {
            let name = util::file_name(&path);
            if SKIP_DIRS.contains(&name.as_str()) {
                continue;
            }
            walk_inner(&path, depth + 1, max_depth, max_files, files);
        } else if file_type.is_file() {
            files.push(path);
        }
    }
}

fn relative_path(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
        .replace('\\', "/")
}

fn marker(line: &str) -> Option<&'static str> {
    for marker in ["TODO", "FIXME", "HACK", "XXX"] {
        if let Some(index) = line.find(marker) {
            let before_ok = index == 0
                || !line[..index]
                    .chars()
                    .last()
                    .map(|c| c.is_ascii_alphanumeric() || c == '_')
                    .unwrap_or(false);
            if before_ok {
                return Some(marker);
            }
        }
    }
    None
}

fn human_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} {}", bytes, UNITS[unit])
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

fn gitignore_help() -> String {
    "Usage: xfetch dev project gitignore [--json]\n\nSuggest .gitignore patterns for the detected project type.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

fn todo_help() -> String {
    "Usage: xfetch dev project todo [--json]\n\nScan TODO/FIXME/HACK/XXX markers.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

fn size_help() -> String {
    "Usage: xfetch dev project size [--limit N] [--json]\n\nShow the largest files and directories.\n\nOptions:\n  --limit <N>  Number of entries (default: 15)\n  --json       Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_markers() {
        assert_eq!(marker("// TODO: fix this"), Some("TODO"));
        assert_eq!(marker("// FIXME later"), Some("FIXME"));
        assert_eq!(marker("nottodo"), None);
        assert_eq!(marker("clean line"), None);
    }

    #[test]
    fn formats_bytes() {
        assert_eq!(human_bytes(2048), "2.0 KiB");
    }
}
