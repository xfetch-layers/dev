use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use serde_json::{Value, json};

use reviewers::DocFormat;
use reviewers::formats::links::{anchors, extract};

use super::status::link_status;
use crate::features::util;

pub(super) struct Summary {
    pub(super) files: usize,
    pub(super) links: usize,
    pub(super) broken: Vec<Value>,
    pub(super) entries: Vec<Value>,
}

pub(super) fn check(files: &[(PathBuf, DocFormat)], all: bool) -> Summary {
    let mut total_links = 0usize;
    let mut broken = Vec::new();
    let mut entries = Vec::new();
    let mut anchor_cache: HashMap<PathBuf, Option<HashSet<String>>> = HashMap::new();
    for (file, format) in files {
        let file_name = file.display().to_string();
        let Ok(text) = util::read_text(file, util::MAX_FILE_BYTES) else {
            continue;
        };
        let known_anchors = anchors(*format, &text);
        for link in extract(*format, &text) {
            total_links += 1;
            let target = link.target;
            let status = link_status(
                file,
                &file_name,
                link.line,
                &target,
                &known_anchors,
                &mut anchor_cache,
                &mut broken,
            );
            if all {
                entries.push(json!({
                    "file": &file_name,
                    "line": link.line,
                    "link": &target,
                    "status": status,
                }));
            }
        }
    }
    Summary {
        files: files.len(),
        links: total_links,
        broken,
        entries,
    }
}
