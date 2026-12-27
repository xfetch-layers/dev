use std::path::{Path, PathBuf};

use crate::features::util;

pub(super) fn collect_all(cwd: Option<&str>, paths: &[String]) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for path in paths {
        let resolved = util::resolve(cwd, path);
        collect(&resolved, &mut files);
    }
    files
}

fn collect(path: &Path, files: &mut Vec<PathBuf>) {
    if path.is_file() {
        if is_shell(path) {
            files.push(path.to_path_buf());
        }
        return;
    }
    if !path.is_dir() {
        return;
    }
    let Ok(entries) = std::fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        let child = entry.path();
        if child.is_dir() {
            let name = util::file_name(&child);
            if matches!(name.as_str(), ".git" | "target" | "node_modules" | "vendor") {
                continue;
            }
            collect(&child, files);
        } else if child.is_file() && is_shell(&child) {
            files.push(child);
        }
    }
}

fn is_shell(path: &Path) -> bool {
    if matches!(
        path.extension().and_then(|extension| extension.to_str()),
        Some("sh") | Some("bash") | Some("zsh")
    ) {
        return true;
    }
    let Ok(metadata) = std::fs::metadata(path) else {
        return false;
    };
    if metadata.len() > 64 * 1024 {
        return false;
    }
    std::fs::read(path)
        .ok()
        .and_then(|bytes| {
            let first_line = bytes.split(|byte| *byte == b'\n').next()?.to_vec();
            String::from_utf8(first_line).ok()
        })
        .map(|line| line.starts_with("#!") && line.contains("sh"))
        .unwrap_or(false)
}
