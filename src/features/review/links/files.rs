use std::path::{Path, PathBuf};

use reviewers::{DocFormat, detect_format};

use crate::features::util;

const MAX_FILES: usize = 500;

fn supported_format(path: &Path) -> Option<DocFormat> {
    match detect_format(path) {
        Some(
            format @ (DocFormat::Markdown
            | DocFormat::Html
            | DocFormat::Css
            | DocFormat::Svg
            | DocFormat::Xml
            | DocFormat::Rst
            | DocFormat::Asciidoc
            | DocFormat::Org
            | DocFormat::Tex
            | DocFormat::Typst
            | DocFormat::Bib
            | DocFormat::Proto
            | DocFormat::OpenApi
            | DocFormat::AsyncApi
            | DocFormat::JsonSchema
            | DocFormat::Json
            | DocFormat::Jsonc
            | DocFormat::Json5
            | DocFormat::Jsonl
            | DocFormat::Yaml
            | DocFormat::Ics),
        ) => Some(format),
        _ => None,
    }
}

pub(super) fn collect_files(path: &Path) -> Result<Vec<(PathBuf, DocFormat)>, String> {
    if path.is_file() {
        return supported_format(path)
            .map(|format| vec![(path.to_path_buf(), format)])
            .ok_or_else(|| format!("unsupported file type for links '{}'", path.display()));
    }
    if !path.is_dir() {
        return Err(format!("'{}' does not exist", path.display()));
    }
    let mut files = Vec::new();
    walk(path, 0, &mut files);
    files.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(files)
}

fn walk(dir: &Path, depth: usize, files: &mut Vec<(PathBuf, DocFormat)>) {
    if depth > 12 || files.len() >= MAX_FILES {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if files.len() >= MAX_FILES {
            return;
        }
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            let name = util::file_name(&path);
            if matches!(name.as_str(), ".git" | "target" | "node_modules" | "vendor") {
                continue;
            }
            walk(&path, depth + 1, files);
        } else if file_type.is_file()
            && let Some(format) = supported_format(&path)
        {
            files.push((path, format));
        }
    }
}
