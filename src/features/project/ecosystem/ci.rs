use serde_json::{Value, json};

use crate::features::FeatureResult;
use crate::features::project::health::ci_files;
use crate::features::project::root as project_root;
use crate::features::to_json;

use super::args::parse_json;

pub(crate) fn ci(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let (json_output, help) = parse_json(args, ci_help)?;
    if help {
        return Ok(FeatureResult::ok(ci_help()));
    }
    let root = project_root(cwd)?;
    let files = ci_files(&root);
    let mut workflows = Vec::new();
    for file in &files {
        if !file.starts_with(".github/workflows/") {
            continue;
        }
        let path = root.join(file);
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let name = text
            .lines()
            .find_map(|line| line.trim().strip_prefix("name:"))
            .map(|value| value.trim().trim_matches('"').to_string());
        let triggers = parse_triggers(&text);
        workflows.push(json!({ "path": file, "name": name, "triggers": triggers }));
    }
    let value = json!({ "files": files, "workflows": workflows });
    let output = if json_output {
        to_json(&value)?
    } else if files.is_empty() {
        "no CI configuration found".to_string()
    } else {
        let mut text = format!("CI configs: {}\n", files.len());
        for file in &files {
            text.push_str(file);
            text.push('\n');
        }
        for workflow in &workflows {
            if let Some(name) = workflow["name"].as_str() {
                let triggers = workflow["triggers"]
                    .as_array()
                    .map(|values| values.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", "))
                    .unwrap_or_default();
                text.push_str(&format!(
                    "  {} -> {name} [{triggers}]\n",
                    workflow["path"].as_str().unwrap_or("")
                ));
            }
        }
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}

fn parse_triggers(text: &str) -> Vec<String> {
    let mut triggers = Vec::new();
    let mut in_on = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("on:") {
            in_on = true;
            let inline = trimmed.trim_start_matches("on:").trim();
            if !inline.is_empty() {
                triggers.push(inline.trim_matches(|c| c == '[' || c == ']').to_string());
                in_on = false;
            }
            continue;
        }
        if in_on {
            if line.starts_with("  ") && !line.trim_start().starts_with('-') {
                let key = line.trim().trim_end_matches(':');
                if !key.is_empty() && !key.contains(' ') {
                    triggers.push(key.to_string());
                }
            } else if !line.starts_with(' ') && !trimmed.is_empty() {
                in_on = false;
            }
        }
    }
    triggers
}

fn ci_help() -> String {
    "Usage: xfetch dev project ci [--json]\n\nDetect CI configuration and GitHub workflow triggers.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_workflow_triggers() {
        let text = "name: CI\non:\n  push:\n  pull_request:\n  workflow_dispatch:\njobs:\n";
        assert_eq!(
            parse_triggers(text),
            vec!["push", "pull_request", "workflow_dispatch"]
        );
    }
}
