use std::path::{Path, PathBuf};

use reviewers::imports::is_supported;

use crate::features::util;

pub(super) fn collect_files(path: &Path) -> Result<Vec<PathBuf>, String> {
    if path.is_file() {
        return is_supported(path)
            .then(|| vec![path.to_path_buf()])
            .ok_or_else(|| format!("unsupported file type for imports '{}'", path.display()));
    }
    if !path.is_dir() {
        return Err(format!("'{}' does not exist", path.display()));
    }
    let mut files = Vec::new();
    walk(path, &mut files);
    files.sort();
    Ok(files)
}

fn walk(dir: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            let name = util::file_name(&path);
            if matches!(name.as_str(), ".git" | "target" | "node_modules" | "vendor") {
                continue;
            }
            walk(&path, files);
        } else if file_type.is_file() && is_supported(&path) {
            files.push(path);
        }
    }
}
