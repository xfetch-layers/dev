mod help;
use help::help;
use serde_json::json;

use crate::features::FeatureResult;
use crate::features::util;

use reviewers::changelog::validate;

pub(crate) fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    if args.iter().any(|arg| crate::features::util::is_help(arg)) {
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
    let path = path.unwrap_or_else(|| "CHANGELOG.md".to_string());
    let resolved = util::resolve(cwd, &path);
    let text = util::read_text(&resolved, 256 * 1024)?;
    let report = validate(&text);
    let valid = report.errors.is_empty();
    let versions: Vec<serde_json::Value> = report
        .versions
        .iter()
        .map(|version| json!({ "version": version.version, "date": version.date }))
        .collect();

    let output = if json_output {
        let value = json!({
            "path": resolved.display().to_string(),
            "valid": valid,
            "versions": &versions,
            "errors": &report.errors,
        });
        crate::features::to_json(&value)?
    } else if valid {
        format!(
            "ok: {} ({} version(s))",
            resolved.display(),
            versions.len()
        )
    } else {
        let mut text = format!("invalid: {}\n", resolved.display());
        for error in &report.errors {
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
