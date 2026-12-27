use std::collections::BTreeMap;

use super::super::catalog::Definition;
use super::{Source, SourceKind};

pub(super) type Matched = BTreeMap<&'static str, (&'static Definition, Vec<Source>)>;

pub(super) fn record(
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
