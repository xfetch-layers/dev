use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;

pub(crate) fn resolve(cwd: Option<&str>, path: &str) -> PathBuf {
    let path = Path::new(path);
    if path.is_absolute() {
        return path.to_path_buf();
    }
    let base = cwd
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."));
    base.join(path)
}

pub(crate) fn project_root(cwd: Option<&str>) -> Result<PathBuf, String> {
    match cwd.filter(|value| !value.is_empty()) {
        Some(cwd) => Ok(PathBuf::from(cwd)),
        None => {
            std::env::current_dir().map_err(|error| format!("cannot read current dir: {error}"))
        }
    }
}

pub(crate) fn display_path(path: &Path) -> String {
    std::fs::canonicalize(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .display()
        .to_string()
}

pub(crate) fn read_text(path: &Path, limit: u64) -> Result<String, String> {
    let metadata = std::fs::metadata(path)
        .map_err(|error| format!("cannot read '{}': {error}", path.display()))?;
    if !metadata.is_file() {
        return Err(format!("'{}' is not a file", path.display()));
    }
    if metadata.len() > limit {
        return Err(format!(
            "'{}' exceeds the {} KiB limit",
            path.display(),
            limit / 1024
        ));
    }
    let bytes = std::fs::read(path)
        .map_err(|error| format!("cannot read '{}': {error}", path.display()))?;
    String::from_utf8(bytes).map_err(|_| format!("'{}' is not valid UTF-8", path.display()))
}

pub(crate) fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

pub(crate) fn file_name(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("")
        .to_string()
}
