use std::path::Path;

use serde_json::Value;

use crate::features::FeatureResult;
use crate::features::util;

mod validate;

pub(crate) use validate::validate;

pub(crate) fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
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
    let doc = read_json(&doc_resolved)?;
    let schema = read_json(&schema_resolved)?;
    let mut errors = Vec::new();
    validate(&schema, &doc, "$", &mut errors);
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

fn read_json(path: &Path) -> Result<Value, String> {
    let text = util::read_text(path, util::MAX_FILE_BYTES)?;
    serde_json::from_str(&text)
        .map_err(|error| format!("cannot parse '{}' as JSON: {error}", path.display()))
}

fn help() -> String {
    "Usage: xfetch dev review schema check <doc> --schema <file> [--json]\n\nValidate JSON against a JSON Schema subset (type, required, properties, enum, const, limits).\n\nOptions:\n  --schema <file>  Schema to validate against\n  --json           Print a JSON object\n  -h, --help\n".to_string()
}
