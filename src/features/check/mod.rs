use serde_json::json;

use xfetch_layer_api::LayerCommand;

use crate::features::FeatureResult;
use crate::features::util;
use crate::features::to_json;

use super::feature::Feature;
use detect::detect;
use render::render;

mod detect;
mod render;

const USAGE: &str = "xfetch dev check [--list] [--run] [--json]";

pub(crate) struct CheckFeature;

pub(crate) static FEATURE: CheckFeature = CheckFeature;

impl Feature for CheckFeature {
    fn name(&self) -> &'static str {
        "check"
    }

    fn summary(&self) -> &'static str {
        "Detect and run project formatters, linters and tests"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "dev check".to_string(),
            description: "Detect and run project formatters, linters and tests".to_string(),
            usage: USAGE.to_string(),
        }
    }
}

fn execute(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut run = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "--run" => run = true,
            "--list" => run = false,
            "-h" | "--help" => return Ok(FeatureResult::ok(help())),
            other => return Err(format!("unknown argument '{other}'\n\n{}", help())),
        }
    }

    let root = util::project_root(cwd)?;
    let commands = detect(&root);
    if commands.is_empty() {
        let output = if json_output {
            to_json(&json!({ "commands": [] }))?
        } else {
            "no known formatter, linter or test command detected".to_string()
        };
        return Ok(FeatureResult::ok(output));
    }

    let (output, failed) = render(&commands, run, json_output, cwd)?;
    if run && failed > 0 {
        Ok(FeatureResult::invalid(output))
    } else {
        Ok(FeatureResult::ok(output))
    }
}

fn help() -> String {
    "Usage: xfetch dev check [--list] [--run] [--json]\n\nDetect project formatters, linters and tests. Report only unless --run is given.\n\nOptions:\n  --run     Execute the detected commands\n  --list    Only list commands (default)\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
