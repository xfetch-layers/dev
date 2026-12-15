mod args;
mod env;
mod toolchain;
pub(crate) mod versions;

use xfetch_layer_api::LayerCommand;

use crate::features::FeatureResult;
use crate::features::to_json;

use super::feature::Feature;

const USAGE: &str = "xfetch dev tools [versions|env|toolchain]";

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
            description: "Installed tool and toolchain versions".to_string(),
            usage: USAGE.to_string(),
        }
    }
}

fn execute(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(first) = args.first() else {
        return versions_command(&[]);
    };
    if matches!(first.as_str(), "-h" | "--help" | "help") {
        return Ok(FeatureResult::ok(help()));
    }
    if first.starts_with('-') {
        return versions_command(args);
    }
    let rest = &args[1..];
    match first.as_str() {
        "versions" | "list" => versions_command(rest),
        "env" => env::env(rest),
        "toolchain" => toolchain::toolchain(rest, cwd),
        other => Err(format!("unknown tools command '{other}'\n\n{}", help())),
    }
}

fn versions_command(args: &[String]) -> Result<FeatureResult, String> {
    let mut json_output = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(versions_help())),
            other => {
                return Err(format!("unknown argument '{other}'\n\n{}", versions_help()));
            }
        }
    }
    let tools = versions::collect();
    let output = if json_output {
        to_json(&versions::json(&tools))?
    } else {
        versions::text(&tools)
    };
    Ok(FeatureResult::ok(output))
}

fn help() -> String {
    format!(
        "Usage: {USAGE}\n\nInstalled tool and toolchain versions.\n\nCommands:\n  versions    Installed tool versions (default)\n  env         OS, shell, terminal, CI and PATH snapshot\n  toolchain   Pinned versions vs installed tools\n\nRun 'xfetch dev tools <command> --help' for command options.\n"
    )
}

fn versions_help() -> String {
    "Usage: xfetch dev tools [versions] [--json]\n\nShow installed tool versions.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
