mod help;
use help::{USAGE, help};

use serde_json::{Value, json};

use crate::features::{FeatureResult, to_json, util};

pub(super) fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    if args.iter().any(|arg| util::is_help(arg)) {
        return Ok(FeatureResult::ok(help()));
    }
    let mut json_output = false;
    let mut line_output = false;
    let mut path = None;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "--line" => line_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(help())),
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{USAGE}"));
            }
            value => {
                if path.is_some() {
                    return Err(format!("only one path is accepted\n\n{USAGE}"));
                }
                path = Some(value.to_string());
            }
        }
    }
    let path = path.ok_or_else(|| format!("missing path\n\n{USAGE}"))?;
    let resolved = util::resolve(cwd, &path);

    let mut doc_args = vec![path.clone(), "--all".to_string()];
    let mut link_args = vec![path, "--all".to_string()];
    if json_output {
        doc_args.push("--json".to_string());
        link_args.push("--json".to_string());
    }
    if line_output {
        doc_args.push("--line".to_string());
    }

    let documents = super::doc::run(&doc_args, cwd)?;
    let links = match super::links::run(&link_args, cwd) {
        Ok(result) => result,
        Err(error)
            if error.contains("no supported files found")
                || error.contains("unsupported file type for links") =>
        {
            FeatureResult::ok(String::new())
        }
        Err(error) => return Err(error),
    };
    let valid = documents.exit_code == 0 && links.exit_code == 0;

    let output = if json_output {
        let document_value: Value = serde_json::from_str(&documents.stdout)
            .map_err(|error| format!("invalid document JSON: {error}"))?;
        let link_value: Value = if links.stdout.is_empty() {
            json!({
                "files": 0,
                "links": 0,
                "broken": [],
                "entries": [],
                "valid": true,
            })
        } else {
            serde_json::from_str(&links.stdout)
                .map_err(|error| format!("invalid link JSON: {error}"))?
        };
        to_json(&json!({
            "path": resolved.display().to_string(),
            "valid": valid,
            "documents": document_value,
            "links": link_value,
        }))?
    } else {
        let mut parts = Vec::new();
        if !documents.stdout.trim().is_empty() {
            parts.push(documents.stdout.trim_end().to_string());
        }
        if !links.stdout.trim().is_empty() {
            parts.push(links.stdout.trim_end().to_string());
        }
        parts.join("\n")
    };

    if valid {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::invalid(output))
    }
}

#[cfg(test)]
mod tests;
