use std::path::PathBuf;

use super::help::help;
use crate::features::util;

pub(super) fn resolve_files(
    cwd: Option<&str>,
    path: Option<String>,
) -> Result<Vec<PathBuf>, String> {
    match path {
        Some(path) => Ok(vec![util::resolve(cwd, &path)]),
        None => {
            let root = util::project_root(cwd)?;
            let mut files = Vec::new();
            for name in ["Cargo.toml", "package.json"] {
                let candidate = root.join(name);
                if candidate.is_file() {
                    files.push(candidate);
                }
            }
            if files.is_empty() {
                return Err(format!(
                    "no Cargo.toml or package.json found in {}\n\n{}",
                    root.display(),
                    help()
                ));
            }
            Ok(files)
        }
    }
}
