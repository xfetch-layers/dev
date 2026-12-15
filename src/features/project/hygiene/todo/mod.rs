use serde_json::json;

use crate::features::FeatureResult;
use crate::features::project::root as project_root;
use crate::features::to_json;
use crate::features::util;

use super::args::parse_json;
use super::super::walk::{MAX_WALK_DEPTH, MAX_WALK_FILES, relative_path, walk};

const MAX_TEXT_FILE: u64 = 1024 * 1024;
const MAX_TODO_MATCHES: usize = 500;

pub(crate) fn todo(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let (json_output, help) = parse_json(args, todo_help)?;
    if help {
        return Ok(FeatureResult::ok(todo_help()));
    }
    let root = project_root(cwd)?;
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
        to_json(&value)?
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

fn todo_help() -> String {
    "Usage: xfetch dev project todo [--json]\n\nScan TODO/FIXME/HACK/XXX markers.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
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
}
