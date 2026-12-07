use std::process::Command;

use serde_json::{Map, Value};

use super::{FeatureResult, to_json};

const USAGE: &str = "xfetch dev tools [--json]";

const TOOLS: &[(&str, &[&str])] = &[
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
];

pub fn run(args: &[String]) -> Result<FeatureResult, String> {
    let mut json_output = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(help())),
            other => return Err(format!("unknown argument '{other}'\n\n{}", help())),
        }
    }

    let tools = collect();
    let output = if json_output {
        to_json(&json(&tools))?
    } else {
        text(&tools)
    };
    Ok(FeatureResult::ok(output))
}

fn help() -> String {
    format!(
        "Usage: {USAGE}\n\nShow installed tool versions.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n"
    )
}

fn collect() -> Vec<(String, Option<String>)> {
    TOOLS
        .iter()
        .map(|(name, args)| ((*name).to_string(), version(name, args)))
        .collect()
}

fn version(name: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(name).args(args).output().ok()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    stdout
        .lines()
        .chain(stderr.lines())
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_string)
}

fn json(tools: &[(String, Option<String>)]) -> Value {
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

fn text(tools: &[(String, Option<String>)]) -> String {
    tools
        .iter()
        .map(|(name, version)| format!("{name}: {}", version.as_deref().unwrap_or("not found")))
        .collect::<Vec<_>>()
        .join("\n")
}
