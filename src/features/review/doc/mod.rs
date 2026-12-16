use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use reviewers::formats::{DocFormat, detect_format, parse_format, validate};
use crate::features::{FeatureResult, to_json};

const USAGE: &str = "xfetch dev review doc <path> [--format auto|<format>] [--json]";
const MAX_DOC_BYTES: u64 = 4 * 1024 * 1024;
const MAX_FILES: usize = 500;
const MAX_DEPTH: usize = 12;

pub(super) fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut format = None;
    let mut path = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(help())),
            "--format" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err(format!("--format needs a value\n\n{USAGE}"));
                };
                format = Some(value.clone());
            }
            value if value.starts_with("--format=") => {
                format = Some(value["--format=".len()..].to_string());
            }
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{USAGE}"));
            }
            value => {
                if path.is_some() {
                    return Err(format!("only one path is accepted\n\n{USAGE}"));
                }
                path = Some(value.to_string());
            }
        }
        index += 1;
    }

    let path = path.ok_or_else(|| format!("missing document path\n\n{USAGE}"))?;
    let resolved = resolve_path(cwd, &path);

    if resolved.is_dir() {
        let format = match format.as_deref() {
            None | Some("auto") => {
                return Err(format!(
                    "directory input requires --format <format>\n\n{USAGE}"
                ));
            }
            Some(value) => {
                parse_format(value).ok_or_else(|| format!("unsupported format '{value}'"))?
            }
        };
        let files = collect_files(&resolved, format);
        if files.is_empty() {
            return Err(format!(
                "no {} files found under '{}'",
                format.as_str(),
                resolved.display()
            ));
        }
        let mut reports = Vec::new();
        for file in &files {
            let report = validate_file(file, format).unwrap_or_else(|error| FileReport {
                path: file.display().to_string(),
                errors: vec![error],
            });
            reports.push(report);
        }
        let invalid = reports.iter().filter(|report| !report.errors.is_empty()).count();
        let output = if json_output {
            multi_json(&resolved, format, &reports, invalid)?
        } else {
            multi_text(&resolved, format, &reports, invalid)
        };
        return if invalid == 0 {
            Ok(FeatureResult::ok(output))
        } else {
            Ok(FeatureResult::invalid(output))
        };
    }

    let format = resolve_format(&resolved, format.as_deref())?;
    let report = validate_file(&resolved, format)?;
    let output = if json_output {
        single_json(&report, format)?
    } else {
        single_text(&report, format)
    };
    if report.errors.is_empty() {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::invalid(output))
    }
}

fn resolve_path(cwd: Option<&str>, path: &str) -> PathBuf {
    match cwd {
        Some(cwd) => Path::new(cwd).join(path),
        None => PathBuf::from(path),
    }
}

fn resolve_format(path: &Path, requested: Option<&str>) -> Result<DocFormat, String> {
    match requested {
        None | Some("auto") => detect_format(path)
            .ok_or_else(|| format!("cannot infer format for '{}'; use --format", path.display())),
        Some(value) => parse_format(value).ok_or_else(|| format!("unsupported format '{value}'")),
    }
}

#[derive(Debug, Clone)]
struct FileReport {
    path: String,
    errors: Vec<String>,
}

impl FileReport {
    fn json(&self) -> Value {
        json!({
            "path": self.path,
            "valid": self.errors.is_empty(),
            "errors": self.errors,
        })
    }
}

fn single_json(report: &FileReport, format: DocFormat) -> Result<String, String> {
    to_json(&json!({
        "path": report.path,
        "format": format.as_str(),
        "valid": report.errors.is_empty(),
        "errors": report.errors,
    }))
}

fn single_text(report: &FileReport, format: DocFormat) -> String {
    if report.errors.is_empty() {
        format!("ok: {} ({})", report.path, format.as_str())
    } else {
        let mut text = format!("invalid: {} ({})\n", report.path, format.as_str());
        for error in &report.errors {
            text.push_str(&format!("- {error}\n"));
        }
        text.trim_end().to_string()
    }
}

fn multi_json(
    root: &Path,
    format: DocFormat,
    reports: &[FileReport],
    invalid: usize,
) -> Result<String, String> {
    let results: Vec<Value> = reports.iter().map(FileReport::json).collect();
    to_json(&json!({
        "path": root.display().to_string(),
        "format": format.as_str(),
        "valid": invalid == 0,
        "files": reports.len(),
        "invalid": invalid,
        "results": results,
    }))
}

fn multi_text(root: &Path, format: DocFormat, reports: &[FileReport], invalid: usize) -> String {
    if invalid == 0 {
        return format!(
            "ok: {} file(s) in {} ({})",
            reports.len(),
            root.display(),
            format.as_str()
        );
    }
    let mut text = format!(
        "invalid: {invalid} of {} file(s) in {} ({})\n",
        reports.len(),
        root.display(),
        format.as_str()
    );
    for report in reports.iter().filter(|report| !report.errors.is_empty()) {
        text.push_str(&format!("\n{}\n", report.path));
        for error in &report.errors {
            text.push_str(&format!("- {error}\n"));
        }
    }
    text.trim_end().to_string()
}

fn validate_file(path: &Path, format: DocFormat) -> Result<FileReport, String> {
    let metadata =
        fs::metadata(path).map_err(|err| format!("cannot read '{}': {err}", path.display()))?;
    if !metadata.is_file() {
        return Err(format!("'{}' is not a file", path.display()));
    }
    if metadata.len() > MAX_DOC_BYTES {
        return Err(format!(
            "'{}' exceeds the {} KiB document limit",
            path.display(),
            MAX_DOC_BYTES / 1024
        ));
    }
    let bytes = fs::read(path).map_err(|err| format!("cannot read '{}': {err}", path.display()))?;
    let path_display = path.display().to_string();
    let text = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(_) => {
            return Ok(FileReport {
                path: path_display,
                errors: vec!["file is not valid UTF-8".to_string()],
            });
        }
    };
    Ok(FileReport {
        path: path_display,
        errors: validate(format, &text),
    })
}

fn collect_files(root: &Path, format: DocFormat) -> Vec<PathBuf> {
    let mut files = Vec::new();
    walk(root, 0, format, &mut files);
    files.sort();
    files
}

fn walk(dir: &Path, depth: usize, format: DocFormat, files: &mut Vec<PathBuf>) {
    if depth > MAX_DEPTH || files.len() >= MAX_FILES {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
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
            let name = path.file_name().and_then(|name| name.to_str()).unwrap_or("");
            if matches!(name, ".git" | "target" | "node_modules" | "vendor") {
                continue;
            }
            walk(&path, depth + 1, format, files);
        } else if file_type.is_file() && format.matches_path(&path) {
            files.push(path);
        }
    }
}

fn help() -> String {
    let formats = DocFormat::ALL
        .iter()
        .map(|format| format.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "Usage: {USAGE}\n\nValidate a document or every document of a directory.\n\nOptions:\n  --format  auto or one of: {formats} (directory input requires an explicit format)\n  --json    Print a JSON object\n  -h, --help\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_file(tag: &str, extension: &str, body: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "xfetch-dev-review-{}-{}-{}",
            tag,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).expect("create temp dir");
        let path = dir.join(format!("doc.{extension}"));
        fs::write(&path, body).expect("write document");
        path
    }

    #[test]
    fn validates_a_json_document() {
        let path = temp_file("json", "json", "{\"a\":1}");
        let report = validate_file(&path, DocFormat::Json).expect("report");
        assert!(report.errors.is_empty());
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn reports_invalid_json() {
        let path = temp_file("bad-json", "json", "{");
        let report = validate_file(&path, DocFormat::Json).expect("report");
        assert!(!report.errors.is_empty());
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn reports_unclosed_markdown_fence() {
        let path = temp_file("markdown", "md", "# Title\n\n```\n");
        let report = validate_file(&path, DocFormat::Markdown).expect("report");
        assert!(report.errors.iter().any(|error| error.contains("unclosed")));
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn reports_markdown_without_title() {
        let path = temp_file("no-title", "md", "## Subtitle\n\nText.\n");
        let report = validate_file(&path, DocFormat::Markdown).expect("report");
        assert!(
            report
                .errors
                .iter()
                .any(|error| error.contains("level-1 heading"))
        );
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn collects_directory_files_by_format() {
        let dir = std::env::temp_dir().join(format!(
            "xfetch-dev-review-dir-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(dir.join("nested")).expect("create temp dir");
        fs::write(dir.join("a.md"), "# A\n").expect("write a");
        fs::write(dir.join("nested/b.md"), "# B\n").expect("write b");
        fs::write(dir.join("c.json"), "{}").expect("write c");
        let files = collect_files(&dir, DocFormat::Markdown);
        assert_eq!(files.len(), 2);
        let _ = fs::remove_dir_all(&dir);
    }
}
