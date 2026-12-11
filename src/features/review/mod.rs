mod changelog;
mod doc;
mod links;
mod markdown;
mod parser;
mod schema;
mod shell;
mod toc;

use xfetch_layer_api::LayerCommand;

use crate::features::FeatureResult;

use super::feature::Feature;

const USAGE: &str = "xfetch dev review <doc|links|shell|changelog|toc|schema> ...";

fn execute(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(action) = args.first() else {
        return Err(format!("usage: {USAGE}"));
    };
    match action.as_str() {
        "-h" | "--help" | "help" => Ok(FeatureResult::ok(help())),
        "doc" => doc::run(&args[1..], cwd),
        "links" => links::run(&args[1..], cwd),
        "shell" => shell::run(&args[1..], cwd),
        "changelog" => changelog::run(&args[1..], cwd),
        "toc" => toc::run(&args[1..], cwd),
        "schema" => schema::run(&args[1..], cwd),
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
        "Review documents, links, scripts and changelogs"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "dev review".to_string(),
            description: "Review documents, links, scripts and changelogs".to_string(),
            usage: USAGE.to_string(),
        }
    }
}

pub(super) fn help() -> String {
    format!(
        "Usage: {USAGE}\n\nReview documents, links, scripts and changelogs.\n\nCommands:\n  doc <path>            Validate JSON, JSONC, TOML or Markdown\n  links <path>          Check relative Markdown links and anchors\n  shell <path>...       Syntax-check shell scripts with -n\n  changelog [path]      Validate a Keep a Changelog file\n  toc <path>            Print or check a Markdown table of contents\n  schema check <doc>    Validate JSON against a JSON Schema subset\n\nRun 'xfetch dev review <command> --help' for command options.\n"
    )
}
