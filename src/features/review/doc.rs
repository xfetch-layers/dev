use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::parser::{DocFormat, detect_format, parse_format, validate};
use crate::features::{FeatureResult, to_json};

const USAGE: &str =
    "xfetch dev review doc <path> [--format auto|json|jsonc|toml|markdown] [--json]";
const MAX_DOC_BYTES: u64 = 4 * 1024 * 1024;

pub(super) fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut format = None;
    let mut path = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(super::help())),
            "--format" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err(format!("--format needs a value\n\n{USAGE}"));
                };
                format = Some(value.clone());
            }
            value if value.starts_with("--format=") => {
                format = Some(value["--format=".len()..].to_string());
            }
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{USAGE}"));
            }
            value => {
                if path.is_some() {
                    return Err(format!("only one document path is accepted\n\n{USAGE}"));
                }
                path = Some(value.to_string());
            }
        }
        index += 1;
    }

    let path = path.ok_or_else(|| format!("missing document path\n\n{USAGE}"))?;
    let resolved = resolve_path(cwd, &path);
    let report = validate_file(&resolved, format.as_deref())?;
    let output = if json_output {
        to_json(&report.json())?
    } else {
        report.text()
    };
    if report.errors.is_empty() {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::invalid(output))
    }
}

fn resolve_path(cwd: Option<&str>, path: &str) -> PathBuf {
    match cwd {
        Some(cwd) => Path::new(cwd).join(path),
        None => PathBuf::from(path),
    }
}

#[derive(Debug, Clone)]
struct Report {
    path: String,
    format: DocFormat,
    errors: Vec<String>,
}

impl Report {
    fn json(&self) -> Value {
        json!({
            "path": self.path,
            "format": self.format.as_str(),
            "valid": self.errors.is_empty(),
            "errors": self.errors,
        })
    }

    fn text(&self) -> String {
        if self.errors.is_empty() {
            format!("ok: {} ({})", self.path, self.format.as_str())
        } else {
            let mut text = format!("invalid: {} ({})\n", self.path, self.format.as_str());
            for error in &self.errors {
                text.push_str(&format!("- {error}\n"));
            }
            text.trim_end().to_string()
        }
    }
}

fn validate_file(path: &Path, requested_format: Option<&str>) -> Result<Report, String> {
    let metadata =
        fs::metadata(path).map_err(|err| format!("cannot read '{}': {err}", path.display()))?;
    if !metadata.is_file() {
        return Err(format!("'{}' is not a file", path.display()));
    }
    if metadata.len() > MAX_DOC_BYTES {
        return Err(format!(
            "'{}' exceeds the {} KiB document limit",
            path.display(),
            MAX_DOC_BYTES / 1024
        ));
    }
    let bytes = fs::read(path).map_err(|err| format!("cannot read '{}': {err}", path.display()))?;
    let format = match requested_format {
        None | Some("auto") => detect_format(path)
            .ok_or_else(|| format!("cannot infer format for '{}'; use --format", path.display()))?,
        Some(value) => {
            parse_format(value).ok_or_else(|| format!("unsupported format '{value}'"))?
        }
    };
    let path_display = path.display().to_string();
    let text = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(_) => {
            return Ok(Report {
                path: path_display,
                format,
                errors: vec!["file is not valid UTF-8".to_string()],
            });
        }
    };
    let errors = validate(format, &text);
    Ok(Report {
        path: path_display,
        format,
        errors,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_file(tag: &str, extension: &str, body: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "xfetch-dev-review-{}-{}-{}",
            tag,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).expect("create temp dir");
        let path = dir.join(format!("doc.{extension}"));
        fs::write(&path, body).expect("write document");
        path
    }

    #[test]
    fn validates_a_json_document() {
        let path = temp_file("json", "json", "{\"a\":1}");
        let report = validate_file(&path, None).expect("report");
        assert!(report.errors.is_empty());
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn reports_invalid_json() {
        let path = temp_file("bad-json", "json", "{");
        let report = validate_file(&path, None).expect("report");
        assert!(!report.errors.is_empty());
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn reports_unclosed_markdown_fence() {
        let path = temp_file("markdown", "md", "# Title\n\n```\n");
        let report = validate_file(&path, None).expect("report");
        assert!(report.errors.iter().any(|error| error.contains("unclosed")));
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }
}
