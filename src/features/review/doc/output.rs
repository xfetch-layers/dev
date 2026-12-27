use serde_json::json;

use reviewers::formats::DocFormat;

use super::report::FileReport;
use crate::features::to_json;

pub(super) fn single_json(
    report: &FileReport,
    format: DocFormat,
    include_lines: bool,
) -> Result<String, String> {
    let mut value = report.json(include_lines);
    value["format"] = json!(format.as_str());
    to_json(&value)
}

pub(super) fn push_error_lines(text: &mut String, report: &FileReport, include_lines: bool) {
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

pub(super) fn single_text(report: &FileReport, format: DocFormat, include_lines: bool) -> String {
    if report.errors.is_empty() {
        format!("ok: {} ({})", report.path, format.as_str())
    } else {
        let mut text = format!("invalid: {} ({})\n", report.path, format.as_str());
        push_error_lines(&mut text, report, include_lines);
        text.trim_end().to_string()
    }
}
