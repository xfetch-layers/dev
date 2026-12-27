use std::fs;
use std::path::{Path, PathBuf};

use reviewers::formats::{DocFormat, detect_format};

pub(super) fn collect_all_files(root: &Path) -> Vec<(PathBuf, DocFormat)> {
    let mut files = Vec::new();
    walk_all(root, &mut files);
    files.sort_by(|left, right| left.0.cmp(&right.0));
    files
}

fn walk_all(dir: &Path, files: &mut Vec<(PathBuf, DocFormat)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|entry| entry.path());
    for entry in entries {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            let name = path.file_name().and_then(|name| name.to_str()).unwrap_or("");
            if matches!(name, ".git" | "target" | "node_modules" | "vendor") {
                continue;
            }
            walk_all(&path, files);
        } else if file_type.is_file()
            && let Some(format) = detect_format(&path)
        {
            files.push((path, format));
        }
    }
}

pub(super) fn collect_files(root: &Path, format: DocFormat) -> Vec<PathBuf> {
    let mut files = Vec::new();
    walk(root, format, &mut files);
    files.sort();
    files
}

fn walk(dir: &Path, format: DocFormat, files: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|entry| entry.path());
    for entry in entries {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            let name = path.file_name().and_then(|name| name.to_str()).unwrap_or("");
            if matches!(name, ".git" | "target" | "node_modules" | "vendor") {
                continue;
            }
            walk(&path, format, files);
        } else if file_type.is_file() && format.matches_path(&path) {
            files.push(path);
        }
    }
}
