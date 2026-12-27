use std::path::{Path, PathBuf};

use super::all_dir::all_directory;
use super::all_output::{all_json, all_text};
use super::args::parse;
use super::format_dir::format_directory;
use super::help::{USAGE, help};
use super::output::{single_json, single_text};
use super::validate::{resolve_format, validate_file};
use crate::features::FeatureResult;

pub(crate) fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(options) = parse(args)? else {
        return Ok(FeatureResult::ok(help()));
    };
    let path = options
        .path
        .clone()
        .ok_or_else(|| format!("missing document path\n\n{USAGE}"))?;
    let resolved = resolve_path(cwd, &path);
    if resolved.is_dir() {
        return if options.all {
            all_directory(&resolved, &options)
        } else {
            format_directory(&resolved, &options)
        };
    }
    let format = resolve_format(&resolved, options.format.as_deref())?;
    let report = validate_file(&resolved, format)?;
    if options.all {
        let invalid = usize::from(!report.errors.is_empty());
        let reports = [(format, report)];
        let output = if options.json {
            all_json(&resolved, &reports, invalid, options.line)?
        } else {
            all_text(&reports, options.line)
        };
        return if invalid == 0 {
            Ok(FeatureResult::ok(output))
        } else {
            Ok(FeatureResult::invalid(output))
        };
    }
    let output = if options.json {
        single_json(&report, format, options.line)?
    } else {
        single_text(&report, format, options.line)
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
