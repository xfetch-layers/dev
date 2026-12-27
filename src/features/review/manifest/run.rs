use super::args::parse;
use super::check::check_manifest;
use super::files::resolve_files;
use super::help::help;
use super::output::finish;
use crate::features::FeatureResult;

pub(crate) fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(options) = parse(args)? else {
        return Ok(FeatureResult::ok(help()));
    };
    let files = resolve_files(cwd, options.path)?;
    let mut entries = Vec::new();
    let mut valid_all = true;
    for file in files {
        let entry = check_manifest(&file);
        if !entry["valid"].as_bool().unwrap_or(false) {
            valid_all = false;
        }
        entries.push(entry);
    }
    finish(entries, valid_all, options.json)
}
