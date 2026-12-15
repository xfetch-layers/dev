use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::features::util;

use super::super::walk::relative_path;
use super::catalog::{Definition, catalog};
use super::manifests::{dependencies, manifest_for};
use super::matchers::{contains_token, dep_matches, file_matches};

const MAX_MANIFEST_BYTES: u64 = 1024 * 1024;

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

type Matched = BTreeMap<&'static str, (&'static Definition, Vec<Source>)>;

pub(super) fn scan(root: &Path, files: &[PathBuf]) -> Scan {
    let mut manifest_count = 0usize;
    let mut matched: Matched = BTreeMap::new();

    for file in files {
        let name = util::file_name(file);
        let lower_name = name.to_ascii_lowercase();
        let relative = relative_path(root, file);
        for definition in catalog() {
            if definition
                .files
                .iter()
                .any(|pattern| file_matches(&lower_name, pattern))
            {
                record(
                    &mut matched,
                    definition,
                    &relative,
                    SourceKind::Config,
                    None,
                );
            }
        }
        let Some(manifest) = manifest_for(&name) else {
            continue;
        };
        manifest_count += 1;
        let Ok(text) = util::read_text(file, MAX_MANIFEST_BYTES) else {
            continue;
        };
        let deps = dependencies(manifest, &text);
        for (dep, version) in &deps {
            for definition in catalog() {
                if definition
                    .deps
                    .iter()
                    .any(|pattern| dep_matches(dep, pattern))
                {
                    record(
                        &mut matched,
                        definition,
                        &relative,
                        SourceKind::Manifest,
                        version.clone(),
                    );
                }
            }
        }
        if manifest.is_heuristic() {
            let lower = text.to_ascii_lowercase();
            for definition in catalog() {
                if definition
                    .deps
                    .iter()
                    .any(|pattern| contains_token(&lower, &pattern.to_ascii_lowercase()))
                {
                    record(
                        &mut matched,
                        definition,
                        &relative,
                        SourceKind::Manifest,
                        None,
                    );
                }
            }
        }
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

fn record(
    matched: &mut Matched,
    definition: &'static Definition,
    path: &str,
    kind: SourceKind,
    version: Option<String>,
) {
    let entry = matched
        .entry(definition.key)
        .or_insert((definition, Vec::new()));
    if let Some(existing) = entry
        .1
        .iter_mut()
        .find(|source| source.path == path && source.kind == kind)
    {
        if existing.version.is_none() && version.is_some() {
            existing.version = version;
        }
        return;
    }
    entry.1.push(Source {
        path: path.to_string(),
        kind,
        version,
    });
}
