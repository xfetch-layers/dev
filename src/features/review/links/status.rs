use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use reviewers::formats::links::{is_external, split_anchor};

use super::anchors::target_anchors;

pub(super) fn link_status(
    file: &Path,
    file_name: &str,
    line: usize,
    target: &str,
    known_anchors: &HashSet<String>,
    anchor_cache: &mut HashMap<PathBuf, Option<HashSet<String>>>,
    broken: &mut Vec<Value>,
) -> &'static str {
    if is_external(target) {
        return "external";
    }
    let (path_part, anchor) = split_anchor(target);
    if path_part.is_empty() {
        if let Some(anchor) = anchor
            && !known_anchors.contains(&anchor)
        {
            broken.push(json!({
                "file": file_name,
                "line": line,
                "link": target,
                "reason": "missing anchor",
            }));
            "missing anchor"
        } else {
            "ok"
        }
    } else {
        let base = file.parent().unwrap_or(Path::new("."));
        let target_path = base.join(&path_part);
        if !target_path.exists() {
            broken.push(json!({
                "file": file_name,
                "line": line,
                "link": target,
                "reason": "missing file",
            }));
            "missing file"
        } else if let Some(anchor) = anchor
            && target_path.is_file()
            && let Some(known) = target_anchors(&target_path, anchor_cache)
            && !known.contains(&anchor)
        {
            broken.push(json!({
                "file": file_name,
                "line": line,
                "link": target,
                "reason": "missing anchor",
            }));
            "missing anchor"
        } else {
            "ok"
        }
    }
}
