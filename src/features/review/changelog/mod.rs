use serde_json::json;

use crate::features::FeatureResult;
use crate::features::util;

use validate::validate;

mod validate;

pub(crate) fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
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
    let path = path.unwrap_or_else(|| "CHANGELOG.md".to_string());
    let resolved = util::resolve(cwd, &path);
    let text = util::read_text(&resolved, 256 * 1024)?;
    let (versions, errors) = validate(&text);
    let valid = errors.is_empty();

    let value = json!({
        "path": resolved.display().to_string(),
        "valid": valid,
        "versions": versions,
        "errors": errors,
    });
    let output = if json_output {
        crate::features::to_json(&value)?
    } else if valid {
        format!(
            "ok: {} ({} version(s))",
            resolved.display(),
            versions.len()
        )
    } else {
        let mut text = format!("invalid: {}\n", resolved.display());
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

fn help() -> String {
    "Usage: xfetch dev review changelog [path] [--json]\n\nValidate a Keep a Changelog file (default: CHANGELOG.md).\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
