use std::path::{Path, PathBuf};

use crate::features::util;

const MAX_FILES: usize = 500;
const MAX_DEPTH: usize = 12;
const SKIP_DIRS: &[&str] = &[".git", "target", "node_modules", "vendor"];

pub(super) fn collect_files(path: &Path) -> Result<Vec<PathBuf>, String> {
    if path.is_file() {
        return Ok(vec![path.to_path_buf()]);
    }
    if !path.is_dir() {
        return Err(format!("'{}' does not exist", path.display()));
    }
    let mut files = Vec::new();
    walk(path, 0, &mut files);
    files.sort();
    Ok(files)
}

pub(super) fn read_text(path: &Path) -> Option<String> {
    let metadata = std::fs::metadata(path).ok()?;
    if !metadata.is_file() || metadata.len() > util::MAX_FILE_BYTES {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    if bytes[..bytes.len().min(4096)].contains(&0) {
        return None;
    }
    String::from_utf8(bytes).ok()
}

fn walk(dir: &Path, depth: usize, files: &mut Vec<PathBuf>) {
    if depth > MAX_DEPTH || files.len() >= MAX_FILES {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|entry| entry.path());
    for entry in entries {
        if files.len() >= MAX_FILES {
            return;
        }
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            let name = util::file_name(&path);
            if SKIP_DIRS.contains(&name.as_str()) {
                continue;
            }
            walk(&path, depth + 1, files);
        } else if file_type.is_file() {
            files.push(path);
        }
    }
}
