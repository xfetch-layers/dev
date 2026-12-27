mod help;
use help::{USAGE, help};
mod detect;
mod ecosystem;
mod format;
mod frameworks;
mod health;
mod hygiene;
pub(crate) mod languages;
mod scripts;
pub(crate) mod walk;

use xfetch_layer_api::LayerCommand;

use crate::features::FeatureResult;
use crate::features::util::is_help;

use super::feature::Feature;

pub(crate) struct ProjectFeature;

pub(crate) static FEATURE: ProjectFeature = ProjectFeature;

pub(crate) use detect::detect as detect_project;

impl Feature for ProjectFeature {
    fn name(&self) -> &'static str {
        "project"
    }

    fn summary(&self) -> &'static str {
        "Project detection, health and hygiene"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "dev project".to_string(),
            description: self.summary().to_string(),
            usage: USAGE.to_string(),
        }
    }
}

fn execute(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(first) = args.first() else {
        return detect::run(&[], cwd);
    };
    if is_help(first) {
        return Ok(FeatureResult::ok(help()));
    }
    if first.starts_with('-') {
        if args.iter().any(|arg| is_help(arg)) {
            return Ok(FeatureResult::ok(help()));
        }
        return detect::run(args, cwd);
    }
    let rest = &args[1..];
    match first.as_str() {
        "detect" | "project" => detect::run(rest, cwd),
        "doctor" => health::doctor(rest, cwd),
        "readme" => health::readme(rest, cwd),
        "license" => health::license(rest, cwd),
        "editorconfig" => health::editorconfig(rest, cwd),
        "structure" => health::structure(rest, cwd),
        "gitignore" => hygiene::gitignore(rest, cwd),
        "env" => hygiene::env(rest, cwd),
        "todo" => hygiene::todo(rest, cwd),
        "scripts" => scripts::scripts(rest, cwd),
        "languages" => languages::languages(rest, cwd),
        "frameworks" => frameworks::frameworks(rest, cwd),
        "size" => hygiene::size(rest, cwd),
        "container" => ecosystem::container(rest, cwd),
        "ports" => ecosystem::ports(rest, cwd),
        "workspace" => ecosystem::workspace(rest, cwd),
        "deps" => ecosystem::deps(rest, cwd),
        "ci" => ecosystem::ci(rest, cwd),
        other => {
            if args.iter().any(|arg| is_help(arg)) {
                Ok(FeatureResult::ok(help()))
            } else {
                Err(format!("unknown project command '{other}'\n\n{}", help()))
            }
        }
    }
}

