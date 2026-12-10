use std::path::Path;

use serde_json::{Value, json};

use xfetch_layer_api::LayerCommand;

use crate::features::FeatureResult;
use crate::features::util;
use crate::features::to_json;

use super::feature::Feature;

const USAGE: &str = "xfetch dev release [check|semver]";

pub(crate) struct ReleaseFeature;

pub(crate) static FEATURE: ReleaseFeature = ReleaseFeature;

impl Feature for ReleaseFeature {
    fn name(&self) -> &'static str {
        "release"
    }

    fn summary(&self) -> &'static str {
        "Release preflight and version consistency"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "dev release".to_string(),
            description: "Release preflight and version consistency".to_string(),
            usage: USAGE.to_string(),
        }
    }
}

fn execute(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(first) = args.first() else {
        return check(&[], cwd);
    };
    if matches!(first.as_str(), "-h" | "--help" | "help") {
        return Ok(FeatureResult::ok(help()));
    }
    if first.starts_with('-') {
        return check(args, cwd);
    }
    let rest = &args[1..];
    match first.as_str() {
        "check" => check(rest, cwd),
        "semver" => semver(rest, cwd),
        other => Err(format!("unknown release command '{other}'\n\n{}", help())),
    }
}

fn check(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(json_output) = parse_json(args, check_help)? else {
        return Ok(FeatureResult::ok(check_help()));
    };
    let root = util::project_root(cwd)?;
    let cargo = cargo_version(&root.join("Cargo.toml"));
    let manifest = manifest_version(&root.join("xfetch-layer.json"));
    let index = index_version(&root.join("index.json"));
    let changelog_version = manifest.clone().or_else(|| cargo.clone());
    let changelog = changelog_version
        .as_deref()
        .map(|version| changelog_mentions(&root.join("CHANGELOG.md"), version));

    let versions = [&cargo, &manifest, &index];
    let consistent = versions
        .iter()
        .filter_map(|value| value.as_deref())
        .collect::<std::collections::HashSet<_>>()
        .len()
        <= 1;
    let clean = git_clean(cwd);
    let tag = manifest
        .as_deref()
        .map(|version| tag_exists(cwd, version));

    let mut checks = Vec::new();
    let mut add = |name: &str, ok: bool, detail: String| {
        checks.push(json!({ "check": name, "status": if ok { "ok" } else { "warn" }, "detail": detail }));
    };
    add("cargo version", cargo.is_some(), cargo.clone().unwrap_or_else(|| "missing".to_string()));
    add("layer manifest", manifest.is_some(), manifest.clone().unwrap_or_else(|| "missing".to_string()));
    add("index version", index.is_some(), index.clone().unwrap_or_else(|| "missing".to_string()));
    add("version consistency", consistent, if consistent { "all versions match".to_string() } else { format!("cargo={cargo:?} manifest={manifest:?} index={index:?}") });
    add("changelog", changelog.unwrap_or(false), format!("mentions {}", changelog_version.unwrap_or_else(|| "?".to_string())));
    add("git clean", clean.unwrap_or(false), match clean { Some(true) => "clean".to_string(), Some(false) => "uncommitted changes".to_string(), None => "not a git repository".to_string() });
    add("git tag", tag.unwrap_or(false), match tag { Some(true) => "tag exists".to_string(), Some(false) => "tag missing".to_string(), None => "no version".to_string() });

    let valid = consistent && cargo.is_some() && manifest.is_some() && index.is_some();
    let value = json!({
        "version": manifest.or_else(|| cargo.clone()),
        "valid": valid,
        "checks": checks,
    });
    let output = if json_output {
        to_json(&value)?
    } else {
        let mut text = format!(
            "release: {}\nvalid: {}\n\n",
            value["version"].as_str().unwrap_or("unknown"),
            if valid { "yes" } else { "no" }
        );
        for entry in &checks {
            text.push_str(&format!(
                "[{}] {:<20} {}\n",
                entry["status"].as_str().unwrap_or(""),
                entry["check"].as_str().unwrap_or(""),
                entry["detail"].as_str().unwrap_or("")
            ));
        }
        text.truncate(text.trim_end().len());
        text
    };
    if valid {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::invalid(output))
    }
}

fn semver(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut candidate = None;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(semver_help())),
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{}", semver_help()));
            }
            value => candidate = Some(value.to_string()),
        }
    }
    let values: Vec<(String, String)> = match candidate {
        Some(value) => vec![("argument".to_string(), value)],
        None => {
            let root = util::project_root(cwd)?;
            let mut values = Vec::new();
            if let Some(value) = cargo_version(&root.join("Cargo.toml")) {
                values.push(("Cargo.toml".to_string(), value));
            }
            if let Some(value) = manifest_version(&root.join("xfetch-layer.json")) {
                values.push(("xfetch-layer.json".to_string(), value));
            }
            if let Some(value) = index_version(&root.join("index.json")) {
                values.push(("index.json".to_string(), value));
            }
            values
        }
    };
    let results: Vec<Value> = values
        .iter()
        .map(|(source, value)| json!({ "source": source, "version": value, "valid": util::is_semver(value) }))
        .collect();
    let invalid = results
        .iter()
        .filter(|entry| !entry["valid"].as_bool().unwrap_or(false))
        .count();
    let value = json!({ "valid": invalid == 0, "invalid": invalid, "versions": results });
    let output = if json_output {
        to_json(&value)?
    } else {
        let mut text = String::new();
        for entry in &results {
            text.push_str(&format!(
                "[{}] {} {}\n",
                if entry["valid"].as_bool().unwrap_or(false) { "ok" } else { "bad" },
                entry["version"].as_str().unwrap_or(""),
                entry["source"].as_str().unwrap_or("")
            ));
        }
        text.truncate(text.trim_end().len());
        text
    };
    if invalid == 0 {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::invalid(output))
    }
}

fn parse_json(args: &[String], help: fn() -> String) -> Result<Option<bool>, String> {
    let mut json_output = false;
    let mut help_requested = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => help_requested = true,
            other => return Err(format!("unknown argument '{other}'\n\n{}", help())),
        }
    }
    Ok((!help_requested).then_some(json_output))
}

fn cargo_version(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let value = util::parse_toml(&text)?;
    value
        .get("package")
        .and_then(|package| package.get("version"))
        .and_then(toml::Value::as_str)
        .map(str::to_string)
}

fn manifest_version(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let value = serde_json::from_str::<Value>(&text).ok()?;
    value
        .get("version")
        .and_then(Value::as_str)
        .map(str::to_string)
}

fn index_version(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let value = serde_json::from_str::<Value>(&text).ok()?;
    value
        .get("entries")
        .and_then(Value::as_array)
        .and_then(|entries| entries.first())
        .and_then(|entry| entry.get("version"))
        .and_then(Value::as_str)
        .map(str::to_string)
}

fn changelog_mentions(path: &Path, version: &str) -> bool {
    std::fs::read_to_string(path)
        .map(|text| text.contains(version))
        .unwrap_or(false)
}

fn git_clean(cwd: Option<&str>) -> Option<bool> {
    let captured = util::run("git", &["status", "--porcelain"], cwd).ok()?;
    if !captured.success {
        return None;
    }
    Some(captured.stdout.trim().is_empty())
}

fn tag_exists(cwd: Option<&str>, version: &str) -> bool {
    for tag in [format!("v{version}"), version.to_string()] {
        if let Ok(captured) = util::run("git", &["tag", "-l", &tag], cwd)
            && captured.success
            && !captured.stdout.trim().is_empty()
        {
            return true;
        }
    }
    false
}

fn help() -> String {
    format!(
        "Usage: {USAGE}\n\nRelease preflight and version consistency.\n\nCommands:\n  check     Verify versions, changelog, git state and tag (default)\n  semver    Validate semver values\n\nRun 'xfetch dev release <command> --help' for command options.\n"
    )
}

fn check_help() -> String {
    "Usage: xfetch dev release [check] [--json]\n\nVerify that Cargo.toml, xfetch-layer.json, index.json and CHANGELOG.md agree.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

fn semver_help() -> String {
    "Usage: xfetch dev release semver [version] [--json]\n\nValidate a version, or all manifest versions when none is given.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_accepts_and_rejects() {
        assert!(util::is_semver("0.2.0"));
        assert!(util::is_semver("v1.2.3-rc.1+build"));
        assert!(!util::is_semver("1.2"));
        assert!(!util::is_semver("main"));
    }
}

