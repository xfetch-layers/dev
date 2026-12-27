use std::path::{Path, PathBuf};

use crate::features::util;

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

pub(crate) fn walk(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    walk_inner(root, &mut files);
    files
}

fn walk_inner(dir: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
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
            walk_inner(&path, files);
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
