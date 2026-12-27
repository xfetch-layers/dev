use std::path::Path;

use serde_json::{Value, json};

use reviewers::formats::DocFormat;

use super::output::push_error_lines;
use super::report::FileReport;
use crate::features::to_json;

pub(super) fn all_json(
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

pub(super) fn all_text(reports: &[(DocFormat, FileReport)], include_lines: bool) -> String {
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
