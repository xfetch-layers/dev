mod help;
use help::help;

use crate::features::FeatureResult;
use crate::features::util;

use reviewers::{InstanceError, validate_instance};

pub(crate) fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    if args.iter().any(|arg| crate::features::util::is_help(arg)) {
        return Ok(FeatureResult::ok(help()));
    }
    let mut json_output = false;
    let mut schema_path = None;
    let mut doc_path = None;
    let mut action_seen = false;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(help())),
            "--schema" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err(format!("--schema needs a value\n\n{}", help()));
                };
                schema_path = Some(value.clone());
            }
            value if value.starts_with("--schema=") => {
                schema_path = Some(value["--schema=".len()..].to_string());
            }
            "check" if !action_seen => action_seen = true,
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{}", help()));
            }
            value => {
                if doc_path.is_some() {
                    return Err(format!("only one document is accepted\n\n{}", help()));
                }
                doc_path = Some(value.to_string());
            }
        }
        index += 1;
    }
    if !action_seen {
        return Err(format!("missing 'check' action\n\n{}", help()));
    }
    let doc_path = doc_path.ok_or_else(|| format!("missing document path\n\n{}", help()))?;
    let schema_path = schema_path.ok_or_else(|| format!("missing --schema\n\n{}", help()))?;

    let doc_resolved = util::resolve(cwd, &doc_path);
    let schema_resolved = util::resolve(cwd, &schema_path);
    let doc_text = util::read_text(&doc_resolved, util::MAX_FILE_BYTES)?;
    let schema_text = util::read_text(&schema_resolved, util::MAX_FILE_BYTES)?;
    let errors = validate_instance(&schema_text, &doc_text).map_err(|error| match error {
        InstanceError::Schema(message) => format!(
            "cannot parse '{}' as JSON Schema: {message}",
            schema_resolved.display()
        ),
        InstanceError::Instance(message) => format!(
            "cannot parse '{}' as JSON: {message}",
            doc_resolved.display()
        ),
    })?;
    let valid = errors.is_empty();

    let value = serde_json::json!({
        "document": doc_resolved.display().to_string(),
        "schema": schema_resolved.display().to_string(),
        "valid": valid,
        "errors": errors,
    });
    let output = if json_output {
        crate::features::to_json(&value)?
    } else if valid {
        format!("ok: {} matches {}", doc_resolved.display(), schema_resolved.display())
    } else {
        let mut text = format!("invalid: {}\n", doc_resolved.display());
        for error in &errors {
            text.push_str(&format!("- {error}\n"));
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

#[cfg(test)]
mod tests;
