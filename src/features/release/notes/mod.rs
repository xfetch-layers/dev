mod help;
use help::help;

use serde_json::json;

use crate::features::FeatureResult;
use crate::features::util;

use super::versions::{cargo_version, manifest_version};

pub(super) fn notes(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    if args.iter().any(|arg| util::is_help(arg)) {
        return Ok(FeatureResult::ok(help()));
    }
    let mut json_output = false;
    let mut path = None;
    let mut version = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json_output = true,
            "--path" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err(format!("--path needs a value\n\n{}", help()));
                };
                path = Some(value.clone());
            }
            value if value.starts_with("--path=") => {
                path = Some(value["--path=".len()..].to_string());
            }
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{}", help()));
            }
            value => {
                if version.is_some() {
                    return Err(format!("only one version is accepted\n\n{}", help()));
                }
                version = Some(value.to_string());
            }
        }
        index += 1;
    }

    let root = util::project_root(cwd)?;
    let version = match version {
        Some(version) => version,
        None => manifest_version(&root.join("xfetch-layer.json"))
            .or_else(|| cargo_version(&root.join("Cargo.toml")))
            .ok_or_else(|| format!("cannot determine version; pass it explicitly\n\n{}", help()))?,
    };
    let resolved = match path {
        Some(path) => util::resolve(cwd, &path),
        None => root.join("CHANGELOG.md"),
    };
    let text = util::read_text(&resolved, 256 * 1024)?;
    let notes = reviewers::changelog::notes(&text, &version);
    let found = notes.is_some();

    let value = json!({
        "path": resolved.display().to_string(),
        "version": version,
        "found": found,
        "notes": notes,
    });
    let output = if json_output {
        crate::features::to_json(&value)?
    } else if let Some(notes) = &notes {
        if notes.is_empty() {
            format!("no notes for {version}")
        } else {
            notes.clone()
        }
    } else {
        format!("no changelog section for {version}")
    };
    if found {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::invalid(output))
    }
}

#[cfg(test)]
mod tests;
