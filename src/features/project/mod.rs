pub(crate) mod detect;
mod ecosystem;
mod format;
mod frameworks;
mod health;
mod hygiene;
mod languages;
mod scripts;
mod walk;

use std::path::PathBuf;

use xfetch_layer_api::LayerCommand;

use crate::features::FeatureResult;
use crate::features::util::project_root;
use crate::features::to_json;

use super::feature::Feature;

const USAGE: &str = "xfetch dev project [detect|doctor|readme|license|editorconfig|structure|gitignore|todo|scripts|languages|frameworks|size|container|workspace|deps|ci]";

pub(crate) struct ProjectFeature;

pub(crate) static FEATURE: ProjectFeature = ProjectFeature;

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
            description: "Project detection, health and hygiene".to_string(),
            usage: USAGE.to_string(),
        }
    }
}

fn execute(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(first) = args.first() else {
        return detect_command(&[], cwd);
    };
    if matches!(first.as_str(), "-h" | "--help" | "help") {
        return Ok(FeatureResult::ok(help()));
    }
    if first.starts_with('-') {
        return detect_command(args, cwd);
    }
    let rest = &args[1..];
    match first.as_str() {
        "detect" | "project" => detect_command(rest, cwd),
        "doctor" => health::doctor(rest, cwd),
        "readme" => health::readme(rest, cwd),
        "license" => health::license(rest, cwd),
        "editorconfig" => health::editorconfig(rest, cwd),
        "structure" => health::structure(rest, cwd),
        "gitignore" => hygiene::gitignore(rest, cwd),
        "todo" => hygiene::todo(rest, cwd),
        "scripts" => scripts::scripts(rest, cwd),
        "languages" => languages::languages(rest, cwd),
        "frameworks" => frameworks::frameworks(rest, cwd),
        "size" => hygiene::size(rest, cwd),
        "container" => ecosystem::container(rest, cwd),
        "workspace" => ecosystem::workspace(rest, cwd),
        "deps" => ecosystem::deps(rest, cwd),
        "ci" => ecosystem::ci(rest, cwd),
        other => Err(format!("unknown project command '{other}'\n\n{}", help())),
    }
}

fn detect_command(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(detect_help())),
            other => {
                return Err(format!("unknown argument '{other}'\n\n{}", detect_help()));
            }
        }
    }
    let root = project_root(cwd)?;
    let project = detect::detect(&root);
    let output = if json_output {
        to_json(&project.json())?
    } else {
        project.text()
    };
    Ok(FeatureResult::ok(output))
}

pub(crate) fn root(cwd: Option<&str>) -> Result<PathBuf, String> {
    project_root(cwd)
}

fn help() -> String {
    format!(
        "Usage: {USAGE}\n\nProject detection, health and hygiene.\n\nCommands:\n  detect         Markers, languages and package managers (default)\n  doctor         Aggregate project health checks\n  readme         README structure check\n  license        License detection and manifest consistency\n  editorconfig   Validate .editorconfig\n  structure      Expected files for the detected project type\n  gitignore      Suggested .gitignore patterns\n  todo           Scan TODO/FIXME/HACK/XXX markers\n  scripts        List script files with type and path\n  languages      Count files, bytes and lines per language\n  frameworks     Detect frameworks and tooling from manifests\n  size           Largest files and directories\n  container      Docker/Compose/devcontainer detection\n  workspace      Cargo workspace members and duplicate versions\n  deps           Lockfile and manifest summary\n  ci             Detected CI configuration\n\nRun 'xfetch dev project <command> --help' for command options.\n"
    )
}

fn detect_help() -> String {
    "Usage: xfetch dev project [detect] [--json]\n\nShow project markers, languages and package managers.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
