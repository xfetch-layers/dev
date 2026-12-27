use std::path::{Path, PathBuf};

use reviewers::hygiene::{Options, check_files};
use serde_json::json;

use super::issues::issues_json;
use crate::features::review::files::read_text;
use crate::features::{FeatureResult, to_json};

pub(super) fn run_dir(
    resolved: &Path,
    files: &[PathBuf],
    json_output: bool,
    max_line: usize,
    options: Options,
) -> Result<FeatureResult, String> {
    let summary = check_files(
        files.iter().filter_map(|file| {
            let text = read_text(file)?;
            Some((file.display().to_string(), text))
        }),
        options,
    );
    let invalid = summary.invalid_files();
    let output = if json_output {
        to_json(&json!({
            "path": resolved.display().to_string(),
            "max_line": max_line,
            "valid": summary.is_valid(),
            "files": summary.files,
            "invalid": invalid,
            "issues": summary.issue_count(),
            "results": summary
                .invalid()
                .map(|report| json!({
                    "path": report.path,
                    "valid": false,
                    "issues": issues_json(report),
                }))
                .collect::<Vec<_>>(),
        }))?
    } else if summary.is_valid() {
        format!("ok: {} file(s) in {}", summary.files, resolved.display())
    } else {
        let mut text = format!(
            "invalid: {invalid} of {} file(s) in {}\n",
            summary.files,
            resolved.display()
        );
        for report in summary.invalid() {
            text.push_str(&format!("\n{}\n", report.path));
            for issue in &report.issues {
                text.push_str(&format!("- {}\n", issue.message));
            }
        }
        text.trim_end().to_string()
    };
    if summary.is_valid() {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::invalid(output))
    }
}
