use serde_json::{Map, Value, json};

use xfetch_layer_api::LayerCommand;

use crate::features::FeatureResult;
use crate::features::to_json;

use super::feature::Feature;

const USAGE: &str = "xfetch dev summary [--json]";

pub(crate) struct SummaryFeature;

pub(crate) static FEATURE: SummaryFeature = SummaryFeature;

impl Feature for SummaryFeature {
    fn name(&self) -> &'static str {
        "summary"
    }

    fn summary(&self) -> &'static str {
        "One-shot project, git and tool overview"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "dev summary".to_string(),
            description: "One-shot project, git and tool overview".to_string(),
            usage: USAGE.to_string(),
        }
    }
}

fn execute(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(help())),
            other => return Err(format!("unknown argument '{other}'\n\n{}", help())),
        }
    }

    let root = crate::features::util::project_root(cwd)?;
    let project = crate::features::project::detect::detect(&root);
    let git = crate::features::git::context::collect(cwd).ok();

    let mut tools = Map::new();
    for (name, version) in crate::features::tools::versions::collect() {
        if matches!(
            name.as_str(),
            "rustc" | "cargo" | "node" | "python3" | "go" | "docker"
        ) {
            tools.insert(
                name,
                version
                    .map(Value::String)
                    .unwrap_or(Value::Null),
            );
        }
    }

    let value = json!({
        "project": project.json(),
        "git": git.as_ref().map(|context| context.json()),
        "tools": Value::Object(tools),
    });
    let output = if json_output {
        to_json(&value)?
    } else {
        let mut text = project.text();
        text.push('\n');
        match &git {
            Some(context) => text.push_str(&context.text()),
            None => text.push_str("git: not a repository"),
        }
        text.push_str("\ntools:");
        for (name, version) in value["tools"].as_object().into_iter().flatten() {
            text.push_str(&format!(
                "\n  {name}: {}",
                version.as_str().unwrap_or("not found")
            ));
        }
        text
    };
    Ok(FeatureResult::ok(output))
}

fn help() -> String {
    "Usage: xfetch dev summary [--json]\n\nCombine project detection, git state and key tool versions.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
