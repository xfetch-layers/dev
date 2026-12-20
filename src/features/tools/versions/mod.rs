mod help;
use help::help;

use serde_json::{Map, Value};

use crate::features::{FeatureResult, to_json, util};

#[cfg(test)]
mod tests;

pub(crate) const TOOLS: &[(&str, &[&str])] = &[
    ("rustc", &["--version"]),
    ("cargo", &["--version"]),
    ("git", &["--version"]),
    ("node", &["--version"]),
    ("npm", &["--version"]),
    ("pnpm", &["--version"]),
    ("yarn", &["--version"]),
    ("python3", &["--version"]),
    ("pip3", &["--version"]),
    ("go", &["version"]),
    ("java", &["-version"]),
    ("docker", &["--version"]),
    ("make", &["--version"]),
    ("cmake", &["--version"]),
    ("bun", &["--version"]),
    ("deno", &["--version"]),
    ("uv", &["--version"]),
    ("rustup", &["--version"]),
    ("terraform", &["version"]),
    ("kubectl", &["version", "--client"]),
    ("helm", &["version", "--short"]),
    ("podman", &["--version"]),
    ("just", &["--version"]),
    ("task", &["--version"]),
    ("shellcheck", &["--version"]),
];

pub(crate) fn collect() -> Vec<(String, Option<String>)> {
    TOOLS
        .iter()
        .map(|(name, args)| ((*name).to_string(), version(name, args)))
        .collect()
}

fn version(name: &str, args: &[&str]) -> Option<String> {
    for candidate in candidates(name) {
        let Ok(captured) = util::run(&candidate, args, None) else {
            continue;
        };
        if let Some(version) =
            version_from_output(captured.success, &captured.stdout, &captured.stderr)
        {
            return Some(version);
        }
    }
    None
}

fn candidates(name: &str) -> Vec<String> {
    #[cfg(windows)]
    if name == "python3" {
        return vec![name.to_string(), "python".to_string(), "py".to_string()];
    }
    vec![name.to_string()]
}

pub(super) fn version_from_output(success: bool, stdout: &str, stderr: &str) -> Option<String> {
    if !success {
        return None;
    }
    stdout
        .lines()
        .chain(stderr.lines())
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_string)
}

pub(crate) fn json(tools: &[(String, Option<String>)]) -> Value {
    let mut map = Map::new();
    for (name, version) in tools {
        map.insert(
            name.clone(),
            version
                .as_ref()
                .map(|value| Value::String(value.clone()))
                .unwrap_or(Value::Null),
        );
    }
    Value::Object(map)
}

pub(crate) fn text(tools: &[(String, Option<String>)]) -> String {
    tools
        .iter()
        .map(|(name, version)| format!("{name}: {}", version.as_deref().unwrap_or("not found")))
        .collect::<Vec<_>>()
        .join("\n")
}

pub(crate) fn run(args: &[String]) -> Result<FeatureResult, String> {
    let Some(json_output) = util::parse_json_args(args, help)? else {
        return Ok(FeatureResult::ok(help()));
    };
    let tools = collect();
    let output = if json_output {
        to_json(&json(&tools))?
    } else {
        text(&tools)
    };
    Ok(FeatureResult::ok(output))
}

