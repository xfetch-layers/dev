mod help;
use help::help;
use serde_json::json;

use crate::features::{FeatureResult, to_json, util};

use super::versions::{
    cargo_version, changelog_mentions, index_version, manifest_version,
};

pub(super) fn check(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(json_output) = util::parse_json_args(args, help)? else {
        return Ok(FeatureResult::ok(help()));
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
    let invalid_semver: Vec<&str> = versions
        .iter()
        .filter_map(|value| value.as_deref())
        .filter(|value| !reviewers::semver::is_valid(value))
        .collect();
    let semver_valid = invalid_semver.is_empty();
    let mut checks = Vec::new();
    let mut add = |name: &str, ok: bool, detail: String| {
        checks.push(json!({ "check": name, "status": if ok { "ok" } else { "warn" }, "detail": detail }));
    };
    add("cargo version", cargo.is_some(), cargo.clone().unwrap_or_else(|| "missing".to_string()));
    add("layer manifest", manifest.is_some(), manifest.clone().unwrap_or_else(|| "missing".to_string()));
    add("index version", index.is_some(), index.clone().unwrap_or_else(|| "missing".to_string()));
    add("version consistency", consistent, if consistent { "all versions match".to_string() } else { format!("cargo={cargo:?} manifest={manifest:?} index={index:?}") });
    add("semver", semver_valid, if semver_valid { "all versions are valid semver".to_string() } else { format!("invalid: {}", invalid_semver.join(", ")) });
    add("changelog", changelog.unwrap_or(false), format!("mentions {}", changelog_version.unwrap_or_else(|| "?".to_string())));

    let valid = consistent && semver_valid && cargo.is_some() && manifest.is_some() && index.is_some();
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

