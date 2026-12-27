use std::path::{Path, PathBuf};

pub(super) fn expand(
    root: &Path,
    patterns: &[String],
    manifests: &[&str],
) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for pattern in patterns {
        let pattern = pattern.trim().trim_start_matches("./");
        if pattern.is_empty() {
            continue;
        }
        if let Some(prefix) = pattern.strip_suffix("/*") {
            let dir = root.join(prefix);
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            let mut children: Vec<PathBuf> = entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| path.is_dir() && has_manifest(path, manifests))
                .collect();
            children.sort();
            paths.extend(children);
        } else {
            let path = root.join(pattern);
            if path.is_dir() && has_manifest(&path, manifests) {
                paths.push(path);
            }
        }
    }
    paths.sort();
    paths.dedup();
    paths
}

fn has_manifest(path: &Path, manifests: &[&str]) -> bool {
    manifests.iter().any(|name| path.join(name).is_file())
}
