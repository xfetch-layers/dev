mod help;
use help::{USAGE, help};
mod all;
mod changelog;
mod doc;
mod files;
mod hygiene;
mod imports;
mod links;
pub(crate) mod lines;
mod manifest;
mod schema;
mod shell;
mod toc;

use xfetch_layer_api::LayerCommand;

use crate::features::FeatureResult;
use crate::features::util::is_help;

use super::feature::Feature;

fn execute(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(action) = args.first() else {
        return Err(format!("usage: {USAGE}\n\n{}", help()));
    };
    if is_help(action) {
        return Ok(FeatureResult::ok(help()));
    }
    if action == "--all" {
        return all::run(&args[1..], cwd);
    }
    if action.starts_with('-') {
        if args.iter().any(|arg| is_help(arg)) {
            return Ok(FeatureResult::ok(help()));
        }
        return Err(format!("unknown argument '{action}'\n\n{}", help()));
    }
    match action.as_str() {
        "all" => all::run(&args[1..], cwd),
        "doc" => doc::run(&args[1..], cwd),
        "imports" => imports::run(&args[1..], cwd),
        "links" => links::run(&args[1..], cwd),
        "lines" => lines::run(&args[1..], cwd),
        "manifest" => manifest::run(&args[1..], cwd),
        "shell" => shell::run(&args[1..], cwd),
        "changelog" => changelog::run(&args[1..], cwd),
        "toc" => toc::run(&args[1..], cwd),
        "schema" => schema::run(&args[1..], cwd),
        "hygiene" | "file-hygiene" => hygiene::run(&args[1..], cwd),
        other => {
            if args.iter().any(|arg| is_help(arg)) {
                Ok(FeatureResult::ok(help()))
            } else {
                Err(format!("unknown review command '{other}'\n\n{}", help()))
            }
        }
    }
}

pub(crate) struct ReviewFeature;

pub(crate) static FEATURE: ReviewFeature = ReviewFeature;

impl Feature for ReviewFeature {
    fn name(&self) -> &'static str {
        "review"
    }

    fn summary(&self) -> &'static str {
        "Review documents, links, imports, code lines, scripts and changelogs"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "dev review".to_string(),
            description: self.summary().to_string(),
            usage: USAGE.to_string(),
        }
    }
}

