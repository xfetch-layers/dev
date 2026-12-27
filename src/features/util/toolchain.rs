use std::path::Path;

mod manifests;
mod markers;
mod versions;

pub(crate) use versions::{tool_version, version_matches};

/// A toolchain version pinned by a project marker file.
pub(crate) struct Pinned {
    pub tool: String,
    pub expected: String,
    pub source: String,
}

pub(crate) fn pinned_toolchain(root: &Path) -> Vec<Pinned> {
    let mut pins = Vec::new();
    markers::collect(root, &mut pins);
    manifests::collect(root, &mut pins);
    pins
}
