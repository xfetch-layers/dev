use std::path::Path;

use super::super::dockerfiles::{discover_dockerfiles, parse_dockerfile};
use super::super::paths::relative;
use super::model::PortEntry;

pub(super) fn collect(root: &Path) -> Vec<PortEntry> {
    let mut entries = Vec::new();
    for path in discover_dockerfiles(root) {
        let (_, _, expose, _, _) = parse_dockerfile(&path);
        for port in expose {
            entries.push(PortEntry {
                source: relative(root, &path),
                kind: "dockerfile",
                service: None,
                port,
            });
        }
    }
    entries
}
