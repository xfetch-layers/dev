use reviewers::hygiene::Options as CheckOptions;

use super::args::parse;
use super::dir::run_dir;
use super::file::run_file;
use super::help::help;
use crate::features::review::files::collect_files;
use crate::features::{FeatureResult, util};

pub(crate) fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(options) = parse(args)? else {
        return Ok(FeatureResult::ok(help()));
    };
    let path = options
        .path
        .ok_or_else(|| format!("missing path\n\n{}", help()))?;
    let resolved = util::resolve(cwd, &path);
    let mut files = collect_files(&resolved)?;
    if files.is_empty() {
        return Err(format!("no files found under '{}'", resolved.display()));
    }
    if let Some(limit) = options.limit {
        files.truncate(limit);
    }
    let check_options = CheckOptions {
        max_line_length: Some(options.max_line),
        ..CheckOptions::default()
    };
    if resolved.is_file() {
        run_file(&resolved, options.json, options.max_line, check_options)
    } else {
        run_dir(&resolved, &files, options.json, options.max_line, check_options)
    }
}
