use std::path::Path;

use serde_json::{Value, json};

use xfetch_layer_api::LayerCommand;

use crate::features::FeatureResult;
use crate::features::util;
use crate::features::to_json;

use super::feature::Feature;

const USAGE: &str = "xfetch dev check [--list] [--run] [--json]";

#[derive(Debug, Clone)]
struct Detected {
    label: String,
    program: String,
    args: Vec<String>,
}

pub(crate) struct CheckFeature;

pub(crate) static FEATURE: CheckFeature = CheckFeature;

impl Feature for CheckFeature {
    fn name(&self) -> &'static str {
        "check"
    }

    fn summary(&self) -> &'static str {
        "Detect and run project formatters, linters and tests"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "dev check".to_string(),
            description: "Detect and run project formatters, linters and tests".to_string(),
            usage: USAGE.to_string(),
        }
    }
}

fn execute(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut run = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "--run" => run = true,
            "--list" => run = false,
            "-h" | "--help" => return Ok(FeatureResult::ok(help())),
            other => return Err(format!("unknown argument '{other}'\n\n{}", help())),
        }
    }

    let root = util::project_root(cwd)?;
    let commands = detect(&root);
    if commands.is_empty() {
        let output = if json_output {
            to_json(&json!({ "commands": [] }))?
        } else {
            "no known formatter, linter or test command detected".to_string()
        };
        return Ok(FeatureResult::ok(output));
    }

    let mut entries = Vec::new();
    let mut failed = 0;
    for command in &commands {
        let available = util::command_exists(&command.program);
        let mut entry = json!({
            "label": command.label,
            "program": command.program,
            "args": command.args,
            "available": available,
        });
        if run && available {
            let borrowed: Vec<&str> = command.args.iter().map(String::as_str).collect();
            let captured = util::run(&command.program, &borrowed, cwd)?;
            if !captured.success {
                failed += 1;
            }
            entry["ran"] = json!(true);
            entry["success"] = json!(captured.success);
            if !captured.stderr.is_empty() {
                entry["stderr"] = json!(captured.stderr);
            }
        }
        entries.push(entry);
    }

    let value = json!({ "commands": entries });
    let output = if json_output {
        to_json(&value)?
    } else {
        let mut text = String::new();
        for entry in &entries {
            let status = if entry["available"].as_bool().unwrap_or(false) {
                if !run {
                    "available"
                } else if entry["success"].as_bool().unwrap_or(false) {
                    "ok"
                } else {
                    "failed"
                }
            } else {
                "missing"
            };
            let args = entry["args"]
                .as_array()
                .map(|args| {
                    args.iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .unwrap_or_default();
            text.push_str(&format!(
                "[{status:<9}] {} {} {}\n",
                entry["program"].as_str().unwrap_or(""),
                args,
                entry["label"].as_str().unwrap_or("")
            ));
            if let Some(stderr) = entry["stderr"].as_str() {
                text.push_str(&format!("  {stderr}\n"));
            }
        }
        text.truncate(text.trim_end().len());
        text
    };

    if run && failed > 0 {
        Ok(FeatureResult::invalid(output))
    } else {
        Ok(FeatureResult::ok(output))
    }
}

fn detect(root: &Path) -> Vec<Detected> {
    let mut commands = Vec::new();
    if root.join("Cargo.toml").is_file() {
        commands.push(Detected {
            label: "cargo fmt".to_string(),
            program: "cargo".to_string(),
            args: vec!["fmt".into(), "--all".into(), "--".into(), "--check".into()],
        });
        commands.push(Detected {
            label: "cargo clippy".to_string(),
            program: "cargo".to_string(),
            args: vec![
                "clippy".into(),
                "--all-targets".into(),
                "--".into(),
                "-D".into(),
                "warnings".into(),
            ],
        });
        commands.push(Detected {
            label: "cargo test".to_string(),
            program: "cargo".to_string(),
            args: vec!["test".into()],
        });
    }

    if let Ok(text) = std::fs::read_to_string(root.join("package.json"))
        && let Ok(value) = serde_json::from_str::<Value>(&text)
        && let Some(scripts) = value.get("scripts").and_then(Value::as_object)
    {
        let manager = if root.join("pnpm-lock.yaml").is_file() {
            "pnpm"
        } else if root.join("yarn.lock").is_file() {
            "yarn"
        } else if root.join("bun.lockb").is_file() || root.join("bun.lock").is_file() {
            "bun"
        } else {
            "npm"
        };
        for script in ["lint", "typecheck", "test", "build"] {
            if scripts.contains_key(script) {
                commands.push(Detected {
                    label: format!("{manager} {script}"),
                    program: manager.to_string(),
                    args: vec!["run".into(), script.into()],
                });
            }
        }
    }

    if let Ok(text) = std::fs::read_to_string(root.join("pyproject.toml"))
        && let Some(value) = util::parse_toml(&text)
    {
        if value
            .get("tool")
            .and_then(|tool| tool.get("ruff"))
            .is_some()
        {
            commands.push(Detected {
                label: "ruff".to_string(),
                program: "ruff".to_string(),
                args: vec!["check".into(), ".".into()],
            });
        }
        if value
            .get("tool")
            .and_then(|tool| tool.get("pytest"))
            .is_some()
        {
            commands.push(Detected {
                label: "pytest".to_string(),
                program: "pytest".to_string(),
                args: Vec::new(),
            });
        }
    }

    if let Ok(text) = std::fs::read_to_string(root.join("Makefile"))
        && text.lines().any(|line| line.trim_start().starts_with("check:"))
    {
        commands.push(Detected {
            label: "make check".to_string(),
            program: "make".to_string(),
            args: vec!["check".into()],
        });
    }
    commands
}

fn help() -> String {
    "Usage: xfetch dev check [--list] [--run] [--json]\n\nDetect project formatters, linters and tests. Report only unless --run is given.\n\nOptions:\n  --run     Execute the detected commands\n  --list    Only list commands (default)\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
