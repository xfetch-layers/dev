use std::path::Path;

use reviewers::hygiene::{Options, check_file};
use serde_json::json;

use super::issues::issues_json;
use crate::features::review::files::read_text;
use crate::features::{FeatureResult, to_json};

pub(super) fn run_file(
    resolved: &Path,
    json_output: bool,
    max_line: usize,
    options: Options,
) -> Result<FeatureResult, String> {
    let display = resolved.display().to_string();
    let text = read_text(resolved).ok_or_else(|| {
        format!("cannot read '{display}': not a UTF-8 text file or exceeds the 4 MiB limit")
    })?;
    let report = check_file(&display, &text, options);
    let output = if json_output {
        to_json(&json!({
            "path": resolved.display().to_string(),
            "max_line": max_line,
            "valid": report.is_valid(),
            "issues": issues_json(&report),
        }))?
    } else if report.is_valid() {
        format!("ok: {}", resolved.display())
    } else {
        let mut output = format!("invalid: {}\n", resolved.display());
        for issue in &report.issues {
            output.push_str(&format!("- {}\n", issue.message));
        }
        output.trim_end().to_string()
    };
    if report.is_valid() {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::invalid(output))
    }
}
