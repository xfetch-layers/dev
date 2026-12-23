use std::path::Path;

use super::process::run;
use super::semver::parse_toml;

/// A toolchain version pinned by a project marker file.
pub(crate) struct Pinned {
    pub tool: String,
    pub expected: String,
    pub source: String,
}

pub(crate) fn pinned_toolchain(root: &Path) -> Vec<Pinned> {
    let mut pins = Vec::new();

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

    pins
}

pub(crate) fn tool_version(tool: &str) -> Option<String> {
    let (program, args): (&str, &[&str]) = match tool {
        "rust" => ("rustc", &["--version"]),
        "node" => ("node", &["--version"]),
        "python" => ("python3", &["--version"]),
        "ruby" => ("ruby", &["--version"]),
        "go" => ("go", &["version"]),
        _ => return None,
    };
    let captured = run(program, args, None)
        .ok()
        .filter(|captured| captured.success);
    #[cfg(windows)]
    let captured = captured.or_else(|| {
        if tool == "python" {
            run("python", args, None)
                .ok()
                .filter(|captured| captured.success)
        } else {
            None
        }
    });
    let captured = captured?;
    let text = if captured.stdout.is_empty() {
        captured.stderr
    } else {
        captured.stdout
    };
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_string)
}

pub(crate) fn version_matches(installed: &str, expected: &str) -> bool {
    let expected = expected.trim().trim_start_matches('v').to_ascii_lowercase();
    if expected.is_empty() {
        return false;
    }
    let installed = installed.to_ascii_lowercase();
    installed.contains(&expected)
        || expected
            .split(|c: char| !c.is_ascii_digit() && c != '.')
            .filter(|part| !part.is_empty())
            .any(|part| installed.contains(part))
}
