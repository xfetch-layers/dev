use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::catalog::Definition;

mod file;
mod record;

use record::Matched;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SourceKind {
    Manifest,
    Config,
}

impl SourceKind {
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Manifest => "manifest",
            Self::Config => "config",
        }
    }
}

#[derive(Debug, Clone)]
pub(super) struct Source {
    pub(super) path: String,
    pub(super) kind: SourceKind,
    pub(super) version: Option<String>,
}

pub(super) struct Scan {
    pub(super) manifests: usize,
    pub(super) items: Vec<(&'static Definition, Vec<Source>)>,
}

pub(super) fn scan(root: &Path, files: &[PathBuf]) -> Scan {
    let mut manifest_count = 0usize;
    let mut matched: Matched = BTreeMap::new();
    for file in files {
        file::scan_file(root, file, &mut manifest_count, &mut matched);
    }
    let mut items: Vec<(&'static Definition, Vec<Source>)> = matched.into_values().collect();
    for (_, sources) in &mut items {
        sources.sort_by(|left, right| {
            left.path
                .cmp(&right.path)
                .then_with(|| left.kind.key().cmp(right.kind.key()))
        });
    }
    Scan {
        manifests: manifest_count,
        items,
    }
}
