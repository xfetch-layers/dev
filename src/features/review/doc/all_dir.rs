use std::path::{Path, PathBuf};

use reviewers::formats::{DocFormat, parse_format};

use super::args::Options;
use super::files::collect_all_files;
use super::all_output::{all_json, all_text};
use super::report::FileReport;
use super::validate::validate_file;
use crate::features::FeatureResult;

pub(super) fn all_directory(
    resolved: &Path,
    options: &Options,
) -> Result<FeatureResult, String> {
    let filter = match options.format.as_deref() {
        None | Some("auto") => None,
        Some(value) => Some(
            parse_format(value).ok_or_else(|| format!("unsupported format '{value}'"))?,
        ),
    };
    let files: Vec<(PathBuf, DocFormat)> = collect_all_files(resolved)
        .into_iter()
        .filter(|(_, detected)| filter.is_none_or(|wanted| wanted == *detected))
        .collect();
    if files.is_empty() {
        return Err(format!(
            "no supported documents found under '{}'",
            resolved.display()
        ));
    }
    let mut files = files;
    if let Some(limit) = options.limit {
        files.truncate(limit);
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
    let output = if options.json {
        all_json(resolved, &reports, invalid, options.line)?
    } else {
        all_text(&reports, options.line)
    };
    if invalid == 0 {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::invalid(output))
    }
}
