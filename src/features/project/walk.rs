use std::path::{Path, PathBuf};

use crate::features::util;

pub(crate) const MAX_WALK_FILES: usize = 50_000;
pub(crate) const MAX_WALK_DEPTH: usize = 24;

pub(crate) const SKIP_DIRS: &[&str] = &[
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

pub(crate) fn walk(root: &Path, max_files: usize, max_depth: usize) -> Vec<PathBuf> {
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

pub(crate) fn relative_path(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
        .replace('\\', "/")
}
