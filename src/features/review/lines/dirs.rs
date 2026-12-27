use std::collections::BTreeMap;

use reviewers::Counts;

use super::report::{DirCount, FileCount};

pub(super) fn build(files: &[FileCount]) -> Vec<DirCount> {
    let mut groups: BTreeMap<String, (usize, Counts)> = BTreeMap::new();
    for file in files {
        let dir = file
            .path
            .rsplit_once('/')
            .map(|(dir, _)| dir)
            .filter(|dir| !dir.is_empty())
            .unwrap_or(".")
            .to_string();
        let entry = groups.entry(dir).or_insert((0, Counts::default()));
        entry.0 += 1;
        entry.1.add(file.counts);
    }
    groups
        .into_iter()
        .map(|(path, (files, counts))| DirCount {
            path,
            files,
            counts,
        })
        .collect()
}
