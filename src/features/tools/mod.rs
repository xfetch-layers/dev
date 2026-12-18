mod help;
use help::{USAGE, help};
mod env;
mod paths;
mod toolchain;
mod versions;

pub(crate) use versions::collect as collect_versions;

use xfetch_layer_api::LayerCommand;

use crate::features::FeatureResult;
use crate::features::util::is_help;

use super::feature::Feature;

pub(crate) struct ToolsFeature;

pub(crate) static FEATURE: ToolsFeature = ToolsFeature;

impl Feature for ToolsFeature {
    fn name(&self) -> &'static str {
        "tools"
    }

    fn summary(&self) -> &'static str {
        "Installed tool and toolchain versions"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "dev tools".to_string(),
            description: self.summary().to_string(),
            usage: USAGE.to_string(),
        }
    }
}

fn execute(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(first) = args.first() else {
        return versions::run(&[]);
    };
    if is_help(first) {
        return Ok(FeatureResult::ok(help()));
    }
    if first.starts_with('-') {
        if args.iter().any(|arg| is_help(arg)) {
            return Ok(FeatureResult::ok(help()));
        }
        return versions::run(args);
    }
    let rest = &args[1..];
    match first.as_str() {
        "versions" | "list" => versions::run(rest),
        "env" => env::env(rest),
        "path" | "paths" => paths::paths(rest),
        "toolchain" => toolchain::toolchain(rest, cwd),
        other => {
            if args.iter().any(|arg| is_help(arg)) {
                Ok(FeatureResult::ok(help()))
            } else {
                Err(format!("unknown tools command '{other}'\n\n{}", help()))
            }
        }
    }
}

