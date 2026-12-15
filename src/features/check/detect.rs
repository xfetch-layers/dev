use std::path::Path;

use serde_json::Value;

use crate::features::util;

#[derive(Debug, Clone)]
pub(super) struct Detected {
    pub(super) label: String,
    pub(super) program: String,
    pub(super) args: Vec<String>,
}

pub(super) fn detect(root: &Path) -> Vec<Detected> {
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
