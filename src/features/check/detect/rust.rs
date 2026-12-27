use std::path::Path;

use super::Detected;

pub(super) fn detect(root: &Path, commands: &mut Vec<Detected>) {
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
}
