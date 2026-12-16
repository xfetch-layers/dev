mod help;
use help::help;
use serde_json::{Value, json};

use crate::features::{FeatureResult, to_json, util};

use super::versions::{cargo_version, index_version, manifest_version};

pub(super) fn semver(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    if args.iter().any(|arg| util::is_help(arg)) {
        return Ok(FeatureResult::ok(help()));
    }
    let mut json_output = false;
    let mut candidate = None;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(help())),
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{}", help()));
            }
            value => {
                if candidate.is_some() {
                    return Err(format!("only one version is accepted\n\n{}", help()));
                }
                candidate = Some(value.to_string());
            }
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

#[cfg(test)]
mod tests;
