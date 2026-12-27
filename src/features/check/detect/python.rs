use std::path::Path;

use crate::features::util;

use super::Detected;

pub(super) fn detect(root: &Path, commands: &mut Vec<Detected>) {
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
}
