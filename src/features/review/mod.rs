mod doc;
mod parser;

use xfetch_layer_api::LayerCommand;

use super::FeatureResult;
use super::feature::Feature;

const USAGE: &str =
    "xfetch dev review doc <path> [--format auto|json|jsonc|toml|markdown] [--json]";

fn execute(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(action) = args.first() else {
        return Err(format!("usage: {USAGE}"));
    };
    match action.as_str() {
        "-h" | "--help" | "help" => Ok(FeatureResult::ok(help())),
        "doc" => doc::run(&args[1..], cwd),
        other => Err(format!("unknown review command '{other}'\n\n{USAGE}")),
    }
}

pub(crate) struct ReviewFeature;

pub(crate) static FEATURE: ReviewFeature = ReviewFeature;

impl Feature for ReviewFeature {
    fn name(&self) -> &'static str {
        "review"
    }

    fn summary(&self) -> &'static str {
        "Review a document (review doc <path> [--format ...])"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "dev review doc".to_string(),
            description: "Validate that a document is well formed".to_string(),
            usage: "xfetch dev review doc <path> [--format auto|json|jsonc|toml|markdown] [--json]"
                .to_string(),
        }
    }
}

pub(super) fn help() -> String {
    format!(
        "Usage: {USAGE}\n\nValidate that a document is well formed.\n\nOptions:\n  --format <format>  auto, json, jsonc, toml or markdown (default: auto)\n  --json             Print a JSON report\n  -h, --help\n\nMarkdown checks: balanced fenced code blocks, ATX heading spacing and control characters.\n"
    )
}
