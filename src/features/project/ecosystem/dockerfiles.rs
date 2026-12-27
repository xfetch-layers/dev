use std::path::{Path, PathBuf};

pub(super) fn discover_dockerfiles(root: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .map(|name| name.starts_with("Dockerfile") || name.ends_with(".Dockerfile"))
                    .unwrap_or(false)
        })
        .collect();
    files.sort();
    files
}

pub(super) fn parse_dockerfile(
    path: &Path,
) -> (u64, Vec<String>, Vec<String>, Option<String>, bool) {
    let Ok(text) = std::fs::read_to_string(path) else {
        return (0, Vec::new(), Vec::new(), None, false);
    };
    let mut stages = 0u64;
    let mut base_images = Vec::new();
    let mut expose = Vec::new();
    let mut user = None;
    let mut has_cmd = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        match parts.next().map(str::to_ascii_uppercase).as_deref() {
            Some("FROM") => {
                stages += 1;
                if let Some(image) = parts.next() {
                    base_images.push(image.to_string());
                }
            }
            Some("EXPOSE") => expose.extend(parts.map(str::to_string)),
            Some("USER") => user = parts.next().map(str::to_string),
            Some("CMD") | Some("ENTRYPOINT") => has_cmd = true,
            _ => {}
        }
    }
    (stages, base_images, expose, user, has_cmd)
}
