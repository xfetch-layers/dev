mod help;
use help::{USAGE, help};
mod report;

use xfetch_layer_api::LayerCommand;

use crate::features::FeatureResult;
use crate::features::util;

use super::feature::Feature;

pub(crate) struct SummaryFeature;

pub(crate) static FEATURE: SummaryFeature = SummaryFeature;

impl Feature for SummaryFeature {
    fn name(&self) -> &'static str {
        "summary"
    }

    fn summary(&self) -> &'static str {
        "One-shot project and tool overview"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "dev summary".to_string(),
            description: self.summary().to_string(),
            usage: USAGE.to_string(),
        }
    }
}

fn execute(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    if args.iter().any(|arg| util::is_help(arg)) {
        return Ok(FeatureResult::ok(help()));
    }
    let mut json_output = false;
    let mut line_output = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "--lines" => line_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(help())),
            other => return Err(format!("unknown argument '{other}'\n\n{}", help())),
        }
    }

    Ok(FeatureResult::ok(report::output(
        cwd,
        json_output,
        line_output,
    )?))
}
