use super::collect::{collect_dir, collect_file};
use super::help::help;
use super::options::parse;
use super::render::{text, value};
use crate::features::{FeatureResult, to_json, util};

pub(crate) fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(options) = parse(args)? else {
        return Ok(FeatureResult::ok(help()));
    };

    let report = if options.all {
        let root = util::project_root(cwd)?;
        collect_dir(&root, &options.languages)
    } else {
        let Some(path) = options.path.as_deref() else {
            return Err(format!("missing path or --all\n\n{}", help()));
        };
        let target = util::resolve(cwd, path);
        if target.is_file() {
            collect_file(&target, &options.languages)?
        } else if target.is_dir() {
            collect_dir(&target, &options.languages)
        } else {
            return Err(format!(
                "'{}' is not a file or directory\n\n{}",
                target.display(),
                help()
            ));
        }
    };

    let output = if options.json {
        to_json(&value(&report, &options))?
    } else {
        text(&report, &options)
    };
    Ok(FeatureResult::ok(output))
}
