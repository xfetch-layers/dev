use std::path::Path;

use serde_json::Value;

use super::Detected;

pub(super) fn detect(root: &Path, commands: &mut Vec<Detected>) {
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
}
