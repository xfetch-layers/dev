use std::fs;
use std::path::Path;

use reviewers::formats::{DocFormat, detect_format, parse_format, validate_diagnostics};

use super::report::FileReport;

const MAX_DOC_BYTES: u64 = 4 * 1024 * 1024;

pub(super) fn resolve_format(path: &Path, requested: Option<&str>) -> Result<DocFormat, String> {
    match requested {
        None | Some("auto") => detect_format(path)
            .ok_or_else(|| format!("cannot infer format for '{}'; use --format", path.display())),
        Some(value) => parse_format(value).ok_or_else(|| format!("unsupported format '{value}'")),
    }
}

pub(super) fn validate_file(path: &Path, format: DocFormat) -> Result<FileReport, String> {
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
    let path_display = path.display().to_string();
    let text = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(_) => {
            return Ok(FileReport::from_error(
                path_display,
                "file is not valid UTF-8".to_string(),
            ));
        }
    };
    let diagnostics = validate_diagnostics(format, &text);
    Ok(FileReport::new(path_display, diagnostics, &text))
}
