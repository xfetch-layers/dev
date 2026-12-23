use std::path::{Path, PathBuf};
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
    let resolved = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    clean_windows_prefix(&resolved.display().to_string())
}

#[cfg(windows)]
fn clean_windows_prefix(path: &str) -> String {
    if let Some(rest) = path.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{rest}")
    } else if let Some(rest) = path.strip_prefix(r"\\?\") {
        rest.to_string()
    } else {
        path.to_string()
    }
}

#[cfg(not(windows))]
fn clean_windows_prefix(path: &str) -> String {
    path.to_string()
}

#[cfg(all(test, windows))]
mod tests {
    use super::clean_windows_prefix;

    #[test]
    fn strips_verbatim_prefix_for_display() {
        assert_eq!(clean_windows_prefix(r"\\?\C:\work\repo"), r"C:\work\repo");
        assert_eq!(
            clean_windows_prefix(r"\\?\UNC\server\share\repo"),
            r"\\server\share\repo"
        );
        assert_eq!(clean_windows_prefix(r"C:\work\repo"), r"C:\work\repo");
    }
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

pub(crate) fn file_name(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("")
        .to_string()
}
