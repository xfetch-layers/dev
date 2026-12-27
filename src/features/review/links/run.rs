use super::args::parse;
use super::check::check;
use super::files::collect_files;
use super::help::help;
use super::output::finish;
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
        return Err(format!(
            "no supported files found under '{}'",
            resolved.display()
        ));
    }
    if let Some(limit) = options.limit {
        files.truncate(limit);
    }
    let summary = check(&files, options.all);
    finish(summary, options.json, options.all)
}
