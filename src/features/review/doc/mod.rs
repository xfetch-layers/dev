mod help;
use help::{USAGE, help};
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use reviewers::formats::{DocFormat, detect_format, parse_format, validate};
use crate::features::{FeatureResult, to_json};

const MAX_DOC_BYTES: u64 = 4 * 1024 * 1024;
const MAX_FILES: usize = 500;
const MAX_DEPTH: usize = 12;

pub(super) fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    if args.iter().any(|arg| crate::features::util::is_help(arg)) {
        return Ok(FeatureResult::ok(help()));
    }
    let mut json_output = false;
    let mut line_output = false;
    let mut all = false;
    let mut format = None;
    let mut path = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json_output = true,
            "--line" => line_output = true,
            "--all" => all = true,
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
        if all {
            let filter = match format.as_deref() {
                None | Some("auto") => None,
                Some(value) => Some(parse_format(value).ok_or_else(|| {
                    format!("unsupported format '{value}'")
                })?),
            };
            let files: Vec<(PathBuf, DocFormat)> = collect_all_files(&resolved)
                .into_iter()
                .filter(|(_, detected)| filter.is_none_or(|wanted| wanted == *detected))
                .collect();
            if files.is_empty() {
                return Err(format!(
                    "no supported documents found under '{}'",
                    resolved.display()
                ));
            }
            let mut reports = Vec::new();
            for (file, format) in files {
                let report = validate_file(&file, format).unwrap_or_else(|error| {
                    FileReport::from_error(file.display().to_string(), error)
                });
                reports.push((format, report));
            }
            let invalid = reports
                .iter()
                .filter(|(_, report)| !report.errors.is_empty())
                .count();
            let output = if json_output {
                all_json(&resolved, &reports, invalid, line_output)?
            } else {
                all_text(&reports, line_output)
            };
            return if invalid == 0 {
                Ok(FeatureResult::ok(output))
            } else {
                Ok(FeatureResult::invalid(output))
            };
        }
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
            let report = validate_file(file, format).unwrap_or_else(|error| {
                FileReport::from_error(file.display().to_string(), error)
            });
            reports.push(report);
        }
        let invalid = reports.iter().filter(|report| !report.errors.is_empty()).count();
        let output = if json_output {
            multi_json(&resolved, format, &reports, invalid, line_output)?
        } else {
            multi_text(&resolved, format, &reports, invalid, line_output)
        };
        return if invalid == 0 {
            Ok(FeatureResult::ok(output))
        } else {
            Ok(FeatureResult::invalid(output))
        };
    }

    let format = resolve_format(&resolved, format.as_deref())?;
    let report = validate_file(&resolved, format)?;
    if all {
        let invalid = usize::from(!report.errors.is_empty());
        let reports = [(format, report)];
        let output = if json_output {
            all_json(&resolved, &reports, invalid, line_output)?
        } else {
            all_text(&reports, line_output)
        };
        return if invalid == 0 {
            Ok(FeatureResult::ok(output))
        } else {
            Ok(FeatureResult::invalid(output))
        };
    }
    let output = if json_output {
        single_json(&report, format, line_output)?
    } else {
        single_text(&report, format, line_output)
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
    diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Clone)]
struct Diagnostic {
    message: String,
    line: Option<usize>,
    source: Option<String>,
    context: Vec<ContextLine>,
}

#[derive(Debug, Clone)]
struct ContextLine {
    line: usize,
    text: String,
}

impl Diagnostic {
    fn from_error(message: &str, text: &str) -> Self {
        let line = error_line(message);
        let lines: Vec<&str> = text.lines().collect();
        let (source, context) = match line {
            Some(number) if number >= 1 && number <= lines.len() => {
                let source = lines[number - 1].to_string();
                let start = number.saturating_sub(1).max(1);
                let end = (number + 1).min(lines.len());
                let context = (start..=end)
                    .map(|line| ContextLine {
                        line,
                        text: lines[line - 1].to_string(),
                    })
                    .collect();
                (Some(source), context)
            }
            _ => (None, Vec::new()),
        };
        Self {
            message: message.to_string(),
            line,
            source,
            context,
        }
    }

    fn json(&self) -> Value {
        json!({
            "message": self.message,
            "line": self.line,
            "source": self.source,
            "context": self.context.iter().map(|entry| json!({
                "line": entry.line,
                "text": entry.text,
            })).collect::<Vec<_>>(),
        })
    }
}

fn error_line(message: &str) -> Option<usize> {
    let mut search = message;
    while let Some(index) = search.find("line ") {
        let rest = &search[index + "line ".len()..];
        let digits: String = rest.chars().take_while(|ch| ch.is_ascii_digit()).collect();
        if let Ok(line) = digits.parse::<usize>()
            && line > 0
        {
            return Some(line);
        }
        search = rest;
    }
    None
}

impl FileReport {
    fn new(path: String, errors: Vec<String>, text: &str) -> Self {
        let diagnostics = errors
            .iter()
            .map(|error| Diagnostic::from_error(error, text))
            .collect();
        Self {
            path,
            errors,
            diagnostics,
        }
    }

    fn from_error(path: String, error: String) -> Self {
        Self::new(path, vec![error], "")
    }

    fn json(&self, include_lines: bool) -> Value {
        let mut value = json!({
            "path": self.path,
            "valid": self.errors.is_empty(),
            "errors": self.errors,
        });
        if include_lines {
            value["diagnostics"] = json!(
                self.diagnostics
                    .iter()
                    .map(Diagnostic::json)
                    .collect::<Vec<_>>()
            );
        }
        value
    }
}

fn single_json(report: &FileReport, format: DocFormat, include_lines: bool) -> Result<String, String> {
    let mut value = report.json(include_lines);
    value["format"] = json!(format.as_str());
    to_json(&value)
}

fn push_error_lines(text: &mut String, report: &FileReport, include_lines: bool) {
    if include_lines {
        for diagnostic in &report.diagnostics {
            text.push_str(&format!("- {}\n", diagnostic.message));
            if diagnostic.context.is_empty() {
                continue;
            }
            let width = diagnostic
                .context
                .iter()
                .map(|entry| entry.line.to_string().len())
                .max()
                .unwrap_or(1);
            for entry in &diagnostic.context {
                let marker = if Some(entry.line) == diagnostic.line {
                    ">"
                } else {
                    " "
                };
                text.push_str(&format!(
                    "  {marker} {:>width$} | {}\n",
                    entry.line,
                    entry.text,
                    width = width
                ));
            }
        }
    } else {
        for error in &report.errors {
            text.push_str(&format!("- {error}\n"));
        }
    }
}

fn single_text(report: &FileReport, format: DocFormat, include_lines: bool) -> String {
    if report.errors.is_empty() {
        format!("ok: {} ({})", report.path, format.as_str())
    } else {
        let mut text = format!("invalid: {} ({})\n", report.path, format.as_str());
        push_error_lines(&mut text, report, include_lines);
        text.trim_end().to_string()
    }
}

fn multi_json(
    root: &Path,
    format: DocFormat,
    reports: &[FileReport],
    invalid: usize,
    include_lines: bool,
) -> Result<String, String> {
    let results: Vec<Value> = reports
        .iter()
        .map(|report| report.json(include_lines))
        .collect();
    to_json(&json!({
        "path": root.display().to_string(),
        "format": format.as_str(),
        "valid": invalid == 0,
        "files": reports.len(),
        "invalid": invalid,
        "results": results,
    }))
}

fn multi_text(
    root: &Path,
    format: DocFormat,
    reports: &[FileReport],
    invalid: usize,
    include_lines: bool,
) -> String {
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
        push_error_lines(&mut text, report, include_lines);
    }
    text.trim_end().to_string()
}

fn all_json(
    root: &Path,
    reports: &[(DocFormat, FileReport)],
    invalid: usize,
    include_lines: bool,
) -> Result<String, String> {
    let results: Vec<Value> = reports
        .iter()
        .map(|(format, report)| {
            let mut value = report.json(include_lines);
            value["format"] = json!(format.as_str());
            value
        })
        .collect();
    to_json(&json!({
        "path": root.display().to_string(),
        "format": "all",
        "valid": invalid == 0,
        "files": reports.len(),
        "invalid": invalid,
        "results": results,
    }))
}

fn all_text(reports: &[(DocFormat, FileReport)], include_lines: bool) -> String {
    let mut text = String::new();
    for (format, report) in reports {
        if report.errors.is_empty() {
            text.push_str(&format!("{}: ok ({})\n", report.path, format.as_str()));
            continue;
        }
        let mut errors = String::new();
        push_error_lines(&mut errors, report, include_lines);
        for line in errors.lines() {
            text.push_str(&format!("{}: {line}\n", report.path));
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
            return Ok(FileReport::new(
                path_display,
                vec!["file is not valid UTF-8".to_string()],
                "",
            ));
        }
    };
    let errors = validate(format, &text);
    Ok(FileReport::new(path_display, errors, &text))
}

fn collect_all_files(root: &Path) -> Vec<(PathBuf, DocFormat)> {
    let mut files = Vec::new();
    walk_all(root, 0, &mut files);
    files.sort_by(|left, right| left.0.cmp(&right.0));
    files
}

fn walk_all(dir: &Path, depth: usize, files: &mut Vec<(PathBuf, DocFormat)>) {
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
            walk_all(&path, depth + 1, files);
        } else if file_type.is_file()
            && let Some(format) = detect_format(&path)
        {
            files.push((path, format));
        }
    }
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

#[cfg(test)]
mod tests;
