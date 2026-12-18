mod help;
use help::help;

use serde_json::{Value, json};

use crate::features::FeatureResult;
use crate::features::util;

pub(crate) fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    if args.iter().any(|arg| util::is_help(arg)) {
        return Ok(FeatureResult::ok(help()));
    }
    let mut json_output = false;
    let mut path = None;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(help())),
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{}", help()));
            }
            value => {
                if path.is_some() {
                    return Err(format!("only one path is accepted\n\n{}", help()));
                }
                path = Some(value.to_string());
            }
        }
    }

    let files = match path {
        Some(path) => vec![util::resolve(cwd, &path)],
        None => {
            let root = util::project_root(cwd)?;
            let mut files = Vec::new();
            for name in ["Cargo.toml", "package.json"] {
                let candidate = root.join(name);
                if candidate.is_file() {
                    files.push(candidate);
                }
            }
            if files.is_empty() {
                return Err(format!(
                    "no Cargo.toml or package.json found in {}\n\n{}",
                    root.display(),
                    help()
                ));
            }
            files
        }
    };

    let mut entries = Vec::new();
    let mut valid_all = true;
    for file in files {
        let entry = check_manifest(&file);
        if !entry["valid"].as_bool().unwrap_or(false) {
            valid_all = false;
        }
        entries.push(entry);
    }
    let value = json!({ "valid": valid_all, "manifests": entries });
    let output = if json_output {
        crate::features::to_json(&value)?
    } else {
        let mut text = String::new();
        for entry in &entries {
            text.push_str(&format!(
                "[{}] {} {}\n",
                if entry["valid"].as_bool().unwrap_or(false) { "ok" } else { "bad" },
                entry["path"].as_str().unwrap_or(""),
                entry["version"].as_str().unwrap_or("")
            ));
            for error in entry["errors"].as_array().into_iter().flatten() {
                text.push_str(&format!("  - {}\n", error.as_str().unwrap_or("")));
            }
        }
        text.truncate(text.trim_end().len());
        text
    };
    if valid_all {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::invalid(output))
    }
}

fn check_manifest(file: &std::path::Path) -> Value {
    let path = file.display().to_string();
    let text = match util::read_text(file, util::MAX_FILE_BYTES) {
        Ok(text) => text,
        Err(error) => {
            return json!({
                "path": path,
                "kind": kind(file),
                "valid": false,
                "version": null,
                "errors": [error],
            });
        }
    };
    let name = util::file_name(file);
    if name == "Cargo.toml" || name.ends_with(".toml") {
        return check_cargo(file, &path, &text);
    }
    if name == "package.json" || name.ends_with(".json") {
        return check_package(file, &path, &text);
    }
    json!({
        "path": path,
        "kind": "unknown",
        "valid": false,
        "version": null,
        "errors": ["unsupported manifest; expected Cargo.toml or package.json"],
    })
}

fn kind(file: &std::path::Path) -> &'static str {
    let name = util::file_name(file);
    if name == "Cargo.toml" || name.ends_with(".toml") {
        "cargo"
    } else if name == "package.json" || name.ends_with(".json") {
        "npm"
    } else {
        "unknown"
    }
}

fn check_cargo(_file: &std::path::Path, path: &str, text: &str) -> Value {
    let parsed = match toml::from_str::<toml::Value>(text) {
        Ok(value) => value,
        Err(error) => {
            return json!({
                "path": path,
                "kind": "cargo",
                "valid": false,
                "version": null,
                "errors": [format!("invalid TOML: {error}")],
            });
        }
    };
    let mut errors = Vec::new();
    let mut version = None;
    if let Some(package) = parsed.get("package") {
        if package.get("name").and_then(toml::Value::as_str).is_none() {
            errors.push("package.name is missing or not a string".to_string());
        }
        match package.get("version").and_then(toml::Value::as_str) {
            Some(value) => {
                version = Some(value.to_string());
                if !reviewers::semver::is_valid(value) {
                    errors.push(format!("package.version '{value}' is not valid semver"));
                }
            }
            None if package.get("version").is_some() => {
                errors.push("package.version must be a string".to_string());
            }
            None => errors.push("package.version is missing".to_string()),
        }
    }
    json!({
        "path": path,
        "kind": "cargo",
        "valid": errors.is_empty(),
        "version": version,
        "errors": errors,
    })
}

fn check_package(_file: &std::path::Path, path: &str, text: &str) -> Value {
    let parsed = match serde_json::from_str::<Value>(text) {
        Ok(value) => value,
        Err(error) => {
            return json!({
                "path": path,
                "kind": "npm",
                "valid": false,
                "version": null,
                "errors": [format!("invalid JSON: {error}")],
            });
        }
    };
    let mut errors = Vec::new();
    let mut version = None;
    if parsed.get("name").and_then(Value::as_str).is_none() {
        errors.push("name is missing or not a string".to_string());
    }
    match parsed.get("version") {
        Some(Value::String(value)) => {
            if !reviewers::semver::is_valid(value) {
                errors.push(format!("version '{value}' is not valid semver"));
            }
            version = Some(value.clone());
        }
        Some(_) => errors.push("version must be a string".to_string()),
        None => errors.push("version is missing".to_string()),
    }
    json!({
        "path": path,
        "kind": "npm",
        "valid": errors.is_empty(),
        "version": version,
        "errors": errors,
    })
}

#[cfg(test)]
mod tests;
