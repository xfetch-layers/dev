use std::path::Path;

use crate::features::util::semver::parse_toml;

use super::Pinned;

pub(super) fn collect(root: &Path, pins: &mut Vec<Pinned>) {
    rust_pin(root, pins);
    version_files(root, pins);
}

fn rust_pin(root: &Path, pins: &mut Vec<Pinned>) {
    if let Ok(text) = std::fs::read_to_string(root.join("rust-toolchain.toml"))
        && let Some(value) = parse_toml(&text)
        && let Some(channel) = value
            .get("toolchain")
            .and_then(|toolchain| toolchain.get("channel"))
            .and_then(toml::Value::as_str)
    {
        pins.push(Pinned {
            tool: "rust".to_string(),
            expected: channel.to_string(),
            source: "rust-toolchain.toml".to_string(),
        });
    } else if let Ok(text) = std::fs::read_to_string(root.join("rust-toolchain"))
        && let Some(line) = text.lines().map(str::trim).find(|line| !line.is_empty())
    {
        pins.push(Pinned {
            tool: "rust".to_string(),
            expected: line.to_string(),
            source: "rust-toolchain".to_string(),
        });
    }
}

fn version_files(root: &Path, pins: &mut Vec<Pinned>) {
    for (file, tool) in [
        (".nvmrc", "node"),
        (".node-version", "node"),
        (".python-version", "python"),
        (".ruby-version", "ruby"),
    ] {
        if let Ok(text) = std::fs::read_to_string(root.join(file))
            && let Some(line) = text.lines().map(str::trim).find(|line| !line.is_empty())
        {
            pins.push(Pinned {
                tool: tool.to_string(),
                expected: line.to_string(),
                source: file.to_string(),
            });
        }
    }
}
