mod help;
use help::{USAGE, help};
mod check;
mod notes;
mod semver;
mod versions;

use xfetch_layer_api::LayerCommand;

use crate::features::FeatureResult;
use crate::features::util::is_help;

use super::feature::Feature;

pub(crate) struct ReleaseFeature;

pub(crate) static FEATURE: ReleaseFeature = ReleaseFeature;

impl Feature for ReleaseFeature {
    fn name(&self) -> &'static str {
        "release"
    }

    fn summary(&self) -> &'static str {
        "Release preflight and version consistency"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "dev release".to_string(),
            description: self.summary().to_string(),
            usage: USAGE.to_string(),
        }
    }
}

fn execute(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(first) = args.first() else {
        return check::check(&[], cwd);
    };
    if is_help(first) {
        return Ok(FeatureResult::ok(help()));
    }
    if first.starts_with('-') {
        if args.iter().any(|arg| is_help(arg)) {
            return Ok(FeatureResult::ok(help()));
        }
        return check::check(args, cwd);
    }
    let rest = &args[1..];
    match first.as_str() {
        "check" => check::check(rest, cwd),
        "semver" => semver::semver(rest, cwd),
        "notes" => notes::notes(rest, cwd),
        other => {
            if args.iter().any(|arg| is_help(arg)) {
                Ok(FeatureResult::ok(help()))
            } else {
                Err(format!("unknown release command '{other}'\n\n{}", help()))
            }
        }
    }
}

