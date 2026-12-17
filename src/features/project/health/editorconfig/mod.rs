mod help;
use help::help;
use serde_json::{Value, json};

use crate::features::FeatureResult;
use crate::features::util::project_root;
use crate::features::to_json;
use crate::features::util;

use reviewers::editorconfig::validate;

pub(crate) fn editorconfig(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(json_output) = crate::features::util::parse_json_args(args, help)? else {
        return Ok(FeatureResult::ok(help()));
    };
    let root = project_root(cwd)?;
    let path = root.join(".editorconfig");
    if !path.is_file() {
        let value = json!({ "path": Value::Null, "valid": true, "errors": [], "sections": 0, "note": "no .editorconfig" });
        let output = if json_output {
            to_json(&value)?
        } else {
            "no .editorconfig (ok)".to_string()
        };
        return Ok(FeatureResult::ok(output));
    }
    let text = util::read_text(&path, 256 * 1024)?;
    let report = validate(&text);
    let sections = report.sections;
    let errors = report.errors;
    let valid = errors.is_empty();
    let value = json!({
        "path": util::display_path(&path),
        "valid": valid,
        "sections": sections,
        "errors": errors,
    });
    let output = if json_output {
        to_json(&value)?
    } else if valid {
        format!("ok: {} ({sections} section(s))", util::display_path(&path))
    } else {
        let mut text = format!("invalid: {}\n", util::display_path(&path));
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
