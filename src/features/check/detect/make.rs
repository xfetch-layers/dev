use std::path::Path;

use super::Detected;

pub(super) fn detect(root: &Path, commands: &mut Vec<Detected>) {
    if let Ok(text) = std::fs::read_to_string(root.join("Makefile"))
        && text.lines().any(|line| line.trim_start().starts_with("check:"))
    {
        commands.push(Detected {
            label: "make check".to_string(),
            program: "make".to_string(),
            args: vec!["check".into()],
        });
    }
}
