use serde_json::{Value, json};

use crate::features::project::walk::relative_path;
use crate::features::util;

use super::options::reached;

pub(super) fn scan(
    root: &std::path::Path,
    files: &[std::path::PathBuf],
    limit: Option<usize>,
) -> Vec<Value> {
    let mut matches = Vec::new();
    for file in files {
        if reached(limit, matches.len()) {
            break;
        }
        let Ok(metadata) = std::fs::metadata(file) else {
            continue;
        };
        if !metadata.is_file() {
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
        let relative = relative_path(root, file);
        for (index, line) in text.lines().enumerate() {
            if let Some(kind) = super::marker(line) {
                let comment = util::truncate(line.trim(), 200);
                matches.push(json!({
                    "file": relative,
                    "line": index + 1,
                    "marker": kind,
                    "text": comment,
                }));
                if reached(limit, matches.len()) {
                    break;
                }
            }
        }
    }
    matches
}
