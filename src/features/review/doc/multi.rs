use std::path::Path;

use serde_json::{Value, json};

use reviewers::formats::DocFormat;

use super::output::push_error_lines;
use super::report::FileReport;
use crate::features::to_json;

pub(super) fn multi_json(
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

pub(super) fn multi_text(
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
