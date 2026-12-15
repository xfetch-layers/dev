use serde_json::{Value, json};

use crate::features::FeatureResult;
use crate::features::project::root as project_root;
use crate::features::to_json;
use crate::features::util;

use super::args::parse_json_flag;

pub(crate) fn editorconfig(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(json_output) = parse_json_flag(args, editorconfig_help)? else {
        return Ok(FeatureResult::ok(editorconfig_help()));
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
    let (sections, errors) = validate_editorconfig(&text);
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

fn validate_editorconfig(text: &str) -> (usize, Vec<String>) {
    let mut sections = 0usize;
    let mut errors = Vec::new();
    let mut in_section = false;
    let mut saw_root = false;
    for (number, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') {
            if line.ends_with(']') && line.len() > 2 {
                sections += 1;
                in_section = true;
            } else {
                errors.push(format!("line {}: malformed section header", number + 1));
            }
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            errors.push(format!("line {}: expected 'key = value'", number + 1));
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        if !in_section {
            if key.eq_ignore_ascii_case("root") {
                saw_root = value.eq_ignore_ascii_case("true");
                if !saw_root {
                    errors.push("root must be true at the top of the file".to_string());
                }
            } else {
                errors.push(format!("line {}: property outside a section", number + 1));
            }
            continue;
        }
        if let Some(problem) = validate_editorconfig_property(key, value) {
            errors.push(format!("line {}: {problem}", number + 1));
        }
    }
    if !saw_root {
        errors.push("missing 'root = true'".to_string());
    }
    (sections, errors)
}

fn validate_editorconfig_property(key: &str, value: &str) -> Option<String> {
    let key = key.to_ascii_lowercase();
    let value_lower = value.to_ascii_lowercase();
    match key.as_str() {
        "indent_style" if !matches!(value_lower.as_str(), "tab" | "space") => {
            Some("indent_style must be tab or space".to_string())
        }
        "end_of_line" if !matches!(value_lower.as_str(), "lf" | "crlf" | "cr") => {
            Some("end_of_line must be lf, crlf or cr".to_string())
        }
        "charset"
            if !matches!(
                value_lower.as_str(),
                "utf-8" | "utf-8-bom" | "latin1" | "utf-16be" | "utf-16le"
            ) =>
        {
            Some("charset is not a known value".to_string())
        }
        "trim_trailing_whitespace" | "insert_final_newline"
            if !matches!(value_lower.as_str(), "true" | "false") =>
        {
            Some(format!("{key} must be true or false"))
        }
        "indent_size" | "max_line_length" | "tab_width"
            if !value_lower.eq_ignore_ascii_case("tab") && value_lower.parse::<u32>().is_err() =>
        {
            Some(format!("{key} must be a number or 'tab'"))
        }
        _ => None,
    }
}

fn editorconfig_help() -> String {
    "Usage: xfetch dev project editorconfig [--json]\n\nValidate .editorconfig structure and values.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_editorconfig_values() {
        let (sections, errors) = validate_editorconfig("root = true\n\n[*]\nindent_style = space\nindent_size = 4\n");
        assert_eq!(sections, 1);
        assert!(errors.is_empty());
    }

    #[test]
    fn flags_bad_editorconfig() {
        let (_, errors) = validate_editorconfig("root = true\n\n[*]\nindent_style = tabs\nend_of_line = mac\n");
        assert_eq!(errors.len(), 2);
    }
}
