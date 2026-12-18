mod help;
use help::help;

use std::path::{Path, PathBuf};

use serde_json::json;

use crate::features::{FeatureResult, to_json, util};

use reviewers::imports::{extract, is_external, is_supported, resolve};

const MAX_IMPORTS: usize = 5_000;
const MAX_FILES: usize = 500;

pub(crate) fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    if args.iter().any(|arg| util::is_help(arg)) {
        return Ok(FeatureResult::ok(help()));
    }
    let mut json_output = false;
    let mut all = false;
    let mut path = None;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "--all" => all = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(help())),
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{}", help()));
            }
            value => {
                if path.is_some() {
                    return Err(format!("only one path is accepted\n\n{}", help()));
                }
                path = Some(value.to_string());
            }
        }
    }
    let path = path.ok_or_else(|| format!("missing path\n\n{}", help()))?;
    let resolved = util::resolve(cwd, &path);
    let files = collect_files(&resolved)?;
    if files.is_empty() {
        return Err(format!(
            "no supported files found under '{}'",
            resolved.display()
        ));
    }

    let mut total_imports = 0usize;
    let mut broken = Vec::new();
    let mut entries = Vec::new();
    'files: for file in &files {
        let Ok(text) = util::read_text(file, util::MAX_FILE_BYTES) else {
            continue;
        };
        let file_name = file.display().to_string();
        for import in extract(&text) {
            if total_imports >= MAX_IMPORTS {
                break 'files;
            }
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

    let mut value = json!({
        "files": files.len(),
        "imports": total_imports,
        "broken": broken,
    });
    if all {
        value["valid"] = json!(broken.is_empty());
        value["entries"] = json!(entries);
    }
    let output = if json_output {
        to_json(&value)?
    } else if all {
        if entries.is_empty() {
            format!("ok: 0 import(s) in {} file(s)", files.len())
        } else {
            entries
                .iter()
                .map(|entry| {
                    format!(
                        "{}:{} [{}] {} ({})",
                        entry["file"].as_str().unwrap_or(""),
                        entry["line"].as_u64().unwrap_or(0),
                        entry["kind"].as_str().unwrap_or(""),
                        entry["import"].as_str().unwrap_or(""),
                        entry["status"].as_str().unwrap_or("")
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        }
    } else if broken.is_empty() {
        format!(
            "ok: {} import(s) in {} file(s)",
            total_imports,
            files.len()
        )
    } else {
        let mut text = format!(
            "{} broken import(s) of {} in {} file(s)\n",
            broken.len(),
            total_imports,
            files.len()
        );
        for entry in &broken {
            text.push_str(&format!(
                "{}:{} [{}] {} ({})\n",
                entry["file"].as_str().unwrap_or(""),
                entry["line"].as_u64().unwrap_or(0),
                entry["kind"].as_str().unwrap_or(""),
                entry["import"].as_str().unwrap_or(""),
                entry["reason"].as_str().unwrap_or("")
            ));
        }
        text.truncate(text.trim_end().len());
        text
    };
    if broken.is_empty() {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::invalid(output))
    }
}

fn collect_files(path: &Path) -> Result<Vec<PathBuf>, String> {
    if path.is_file() {
        return is_supported(path)
            .then(|| vec![path.to_path_buf()])
            .ok_or_else(|| format!("unsupported file type for imports '{}'", path.display()));
    }
    if !path.is_dir() {
        return Err(format!("'{}' does not exist", path.display()));
    }
    let mut files = Vec::new();
    walk(path, 0, &mut files);
    files.sort();
    Ok(files)
}

fn walk(dir: &Path, depth: usize, files: &mut Vec<PathBuf>) {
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
        } else if file_type.is_file() && is_supported(&path) {
            files.push(path);
        }
    }
}

#[cfg(test)]
mod tests;
