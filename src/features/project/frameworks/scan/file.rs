use std::path::Path;

use crate::features::util;
use crate::features::project::walk::relative_path;

use super::super::catalog::catalog;
use super::super::manifests::{dependencies, manifest_for};
use super::super::matchers::{contains_token, dep_matches, file_matches};
use super::record::{Matched, record};
use super::SourceKind;

const MAX_MANIFEST_BYTES: u64 = 1024 * 1024;

pub(super) fn scan_file(
    root: &Path,
    file: &Path,
    manifest_count: &mut usize,
    matched: &mut Matched,
) {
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
                matched,
                definition,
                &relative,
                SourceKind::Config,
                None,
            );
        }
    }
    let Some(manifest) = manifest_for(&name) else {
        return;
    };
    *manifest_count += 1;
    let Ok(text) = util::read_text(file, MAX_MANIFEST_BYTES) else {
        return;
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
                    matched,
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
                    matched,
                    definition,
                    &relative,
                    SourceKind::Manifest,
                    None,
                );
            }
        }
    }
}
