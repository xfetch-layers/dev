use std::path::Path;

use reviewers::formats::parse_format;

use super::args::Options;
use super::files::collect_files;
use super::help::USAGE;
use super::multi::{multi_json, multi_text};
use super::report::FileReport;
use super::validate::validate_file;
use crate::features::FeatureResult;

pub(super) fn format_directory(
    resolved: &Path,
    options: &Options,
) -> Result<FeatureResult, String> {
    let format = match options.format.as_deref() {
        None | Some("auto") => {
            return Err(format!(
                "directory input requires --format <format>\n\n{USAGE}"
            ));
        }
        Some(value) => {
            parse_format(value).ok_or_else(|| format!("unsupported format '{value}'"))?
        }
    };
    let mut files = collect_files(resolved, format);
    if files.is_empty() {
        return Err(format!(
            "no {} files found under '{}'",
            format.as_str(),
            resolved.display()
        ));
    }
    if let Some(limit) = options.limit {
        files.truncate(limit);
    }
    let mut reports = Vec::new();
    for file in &files {
        let report = validate_file(file, format).unwrap_or_else(|error| {
            FileReport::from_error(file.display().to_string(), error)
        });
        reports.push(report);
    }
    let invalid = reports
        .iter()
        .filter(|report| !report.errors.is_empty())
        .count();
    let output = if options.json {
        multi_json(resolved, format, &reports, invalid, options.line)?
    } else {
        multi_text(resolved, format, &reports, invalid, options.line)
    };
    if invalid == 0 {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::invalid(output))
    }
}
