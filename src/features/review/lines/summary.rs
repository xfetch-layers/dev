use std::path::PathBuf;

use reviewers::Counts;

use super::collect::collect_dir;

pub(crate) fn summary(cwd: Option<&str>) -> Counts {
    let root = match cwd.filter(|value| !value.is_empty()) {
        Some(value) => PathBuf::from(value),
        None => match std::env::current_dir() {
            Ok(dir) => dir,
            Err(_) => return Counts::default(),
        },
    };
    if !root.is_dir() {
        return Counts::default();
    }
    collect_dir(&root, &[]).totals
}
