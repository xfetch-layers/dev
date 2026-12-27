use std::path::PathBuf;

use serde_json::{Value, json};

use reviewers::imports::{extract, is_external, resolve};

use crate::features::util;

pub(super) struct Summary {
    pub(super) files: usize,
    pub(super) imports: usize,
    pub(super) broken: Vec<Value>,
    pub(super) entries: Vec<Value>,
}

pub(super) fn check(files: &[PathBuf], all: bool) -> Summary {
    let mut total_imports = 0usize;
    let mut broken = Vec::new();
    let mut entries = Vec::new();
    for file in files {
        let Ok(text) = util::read_text(file, util::MAX_FILE_BYTES) else {
            continue;
        };
        let file_name = file.display().to_string();
        for import in extract(&text) {
            total_imports += 1;
            let status = if is_external(&import.specifier) {
                "external"
            } else if resolve(file, &import.specifier, |candidate| candidate.is_file()).is_some() {
                "ok"
            } else {
                broken.push(json!({
                    "file": &file_name,
                    "line": import.line,
                    "import": import.specifier,
                    "kind": import.kind.as_str(),
                    "reason": "missing file",
                }));
                "missing"
            };
            if all {
                entries.push(json!({
                    "file": &file_name,
                    "line": import.line,
                    "import": import.specifier,
                    "kind": import.kind.as_str(),
                    "status": status,
                }));
            }
        }
    }
    Summary {
        files: files.len(),
        imports: total_imports,
        broken,
        entries,
    }
}
