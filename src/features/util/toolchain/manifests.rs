use std::path::Path;

use super::Pinned;

pub(super) fn collect(root: &Path, pins: &mut Vec<Pinned>) {
    tool_versions(root, pins);
    go_mod(root, pins);
    package_json(root, pins);
}

fn tool_versions(root: &Path, pins: &mut Vec<Pinned>) {
    if let Ok(text) = std::fs::read_to_string(root.join(".tool-versions")) {
        for line in text.lines() {
            let mut parts = line.split_whitespace();
            let (Some(plugin), Some(version)) = (parts.next(), parts.next()) else {
                continue;
            };
            if plugin.starts_with('#') {
                continue;
            }
            let tool = match plugin {
                "nodejs" => "node",
                "python" => "python",
                "golang" => "go",
                "ruby" => "ruby",
                "rust" => "rust",
                _ => "other",
            }
            .to_string();
            pins.push(Pinned {
                tool,
                expected: version.to_string(),
                source: ".tool-versions".to_string(),
            });
        }
    }
}

fn go_mod(root: &Path, pins: &mut Vec<Pinned>) {
    if let Ok(text) = std::fs::read_to_string(root.join("go.mod"))
        && let Some(version) = text
            .lines()
            .find_map(|line| line.trim().strip_prefix("go "))
    {
        pins.push(Pinned {
            tool: "go".to_string(),
            expected: version.trim().to_string(),
            source: "go.mod".to_string(),
        });
    }
}

fn package_json(root: &Path, pins: &mut Vec<Pinned>) {
    if let Ok(text) = std::fs::read_to_string(root.join("package.json"))
        && let Ok(value) = serde_json::from_str::<serde_json::Value>(&text)
        && let Some(node) = value
            .get("engines")
            .and_then(|engines| engines.get("node"))
            .and_then(serde_json::Value::as_str)
    {
        pins.push(Pinned {
            tool: "node".to_string(),
            expected: node.to_string(),
            source: "package.json".to_string(),
        });
    }
}
