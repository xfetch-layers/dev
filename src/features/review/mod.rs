mod doc;
mod parser;

use super::FeatureResult;

const USAGE: &str =
    "xfetch dev review doc <path> [--format auto|json|jsonc|toml|markdown] [--json]";

pub fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(action) = args.first() else {
        return Err(format!("usage: {USAGE}"));
    };
    match action.as_str() {
        "-h" | "--help" | "help" => Ok(FeatureResult::ok(help())),
        "doc" => doc::run(&args[1..], cwd),
        other => Err(format!("unknown review command '{other}'\n\n{USAGE}")),
    }
}

pub(super) fn help() -> String {
    format!(
        "Usage: {USAGE}\n\nValidate that a document is well formed.\n\nOptions:\n  --format <format>  auto, json, jsonc, toml or markdown (default: auto)\n  --json             Print a JSON report\n  -h, --help\n\nMarkdown checks: balanced fenced code blocks, ATX heading spacing and control characters.\n"
    )
}
