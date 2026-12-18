mod help;
use help::{USAGE, help};
use serde_json::{Map, Value, json};

use xfetch_layer_api::LayerCommand;

use crate::features::FeatureResult;
use crate::features::to_json;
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

    let root = util::project_root(cwd)?;
    let project = crate::features::project::detect_project(&root);
    let mut tools = Map::new();
    for (name, version) in crate::features::tools::collect_versions() {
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

    let counts = line_output.then(|| crate::features::review::lines::summary(cwd));
    let mut value = json!({
        "project": project.json(),
        "tools": Value::Object(tools),
    });
    if let Some(counts) = &counts {
        value["lines"] = json!({
            "code": counts.code,
            "comments": counts.comments,
            "blank": counts.blank,
        });
    }
    let output = if json_output {
        to_json(&value)?
    } else {
        let mut text = project.text();
        text.push_str("\n\ntools:");
        for (name, version) in value["tools"].as_object().into_iter().flatten() {
            text.push_str(&format!(
                "\n  {name}: {}",
                version.as_str().unwrap_or("not found")
            ));
        }
        if let Some(counts) = &counts {
            text.push_str(&format!(
                "\n\nlines: code {}, comments {}, blank {}",
                counts.code, counts.comments, counts.blank
            ));
        }
        text
    };
    Ok(FeatureResult::ok(output))
}

