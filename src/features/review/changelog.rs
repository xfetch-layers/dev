use serde_json::json;

use crate::features::FeatureResult;
use crate::features::util;

const ALLOWED_SECTIONS: &[&str] = &[
    "added",
    "changed",
    "deprecated",
    "removed",
    "fixed",
    "security",
];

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

fn validate(text: &str) -> (Vec<serde_json::Value>, Vec<String>) {
    let mut versions = Vec::new();
    let mut errors = Vec::new();
    let mut has_h1 = false;
    let mut in_fence = false;
    for (number, raw) in text.lines().enumerate() {
        if raw.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        let line = raw.trim_end();
        if line.starts_with("# ") {
            has_h1 = true;
            continue;
        }
        if let Some(rest) = line.strip_prefix("## ") {
            let (version, date) = parse_version_heading(rest);
            if version.is_empty() {
                errors.push(format!("line {}: version heading has no version", number + 1));
                continue;
            }
            let unreleased = version.eq_ignore_ascii_case("unreleased");
            if !unreleased {
                match &date {
                    Some(date) if valid_date(date) => {}
                    Some(date) => errors.push(format!(
                        "line {}: invalid date '{date}' (expected YYYY-MM-DD)",
                        number + 1
                    )),
                    None => errors.push(format!(
                        "line {}: version {version} is missing a YYYY-MM-DD date",
                        number + 1
                    )),
                }
            }
            versions.push(json!({ "version": version, "date": date }));
            continue;
        }
        if let Some(rest) = line.strip_prefix("### ") {
            let section = rest.split(" - ").next().unwrap_or(rest).trim().to_ascii_lowercase();
            if !ALLOWED_SECTIONS.contains(&section.as_str()) {
                errors.push(format!(
                    "line {}: unknown section '{section}' (expected Added, Changed, Deprecated, Removed, Fixed or Security)",
                    number + 1
                ));
            }
        }
    }
    if !has_h1 {
        errors.push("missing '# Changelog' title".to_string());
    }
    (versions, errors)
}

fn parse_version_heading(rest: &str) -> (String, Option<String>) {
    let rest = rest.trim();
    let (version, tail) = if let Some(stripped) = rest.strip_prefix('[') {
        match stripped.split_once(']') {
            Some((version, tail)) => (version.trim().to_string(), tail.to_string()),
            None => (rest.to_string(), String::new()),
        }
    } else {
        let mut parts = rest.splitn(2, char::is_whitespace);
        (
            parts.next().unwrap_or("").to_string(),
            parts.next().unwrap_or("").to_string(),
        )
    };
    let date = tail
        .split(|c: char| c.is_whitespace() || c == '(' || c == ')')
        .find(|token| looks_like_date(token))
        .map(str::to_string);
    (version, date)
}

fn looks_like_date(token: &str) -> bool {
    let bytes = token.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| matches!(index, 4 | 7) || byte.is_ascii_digit())
}

fn valid_date(date: &str) -> bool {
    if !looks_like_date(date) {
        return false;
    }
    let parts: Vec<&str> = date.split('-').collect();
    let (Ok(year), Ok(month), Ok(day)) = (
        parts[0].parse::<u32>(),
        parts[1].parse::<u32>(),
        parts[2].parse::<u32>(),
    ) else {
        return false;
    };
    (1..=12).contains(&month) && (1..=31).contains(&day) && year >= 1970
}

fn help() -> String {
    "Usage: xfetch dev review changelog [path] [--json]\n\nValidate a Keep a Changelog file (default: CHANGELOG.md).\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_changelog() {
        let text = "# Changelog\n\n## [1.0.0] - 2026-12-10\n\n### Added\n\n- thing\n";
        let (versions, errors) = validate(text);
        assert_eq!(versions.len(), 1);
        assert!(errors.is_empty());
    }

    #[test]
    fn rejects_missing_date_and_bad_section() {
        let text = "# Changelog\n\n## [1.0.0]\n\n### Nope\n";
        let (_, errors) = validate(text);
        assert!(errors.iter().any(|error| error.contains("missing a YYYY-MM-DD")));
        assert!(errors.iter().any(|error| error.contains("unknown section")));
    }

    #[test]
    fn allows_unreleased() {
        let text = "# Changelog\n\n## [Unreleased]\n\n### Fixed\n\n- bug\n";
        let (_, errors) = validate(text);
        assert!(errors.is_empty());
    }
}
