use serde_json::{Value, json};

use super::catalog::Definition;
use super::scan::Source;

mod text;
pub(super) use text::text;

pub(super) fn version_of(sources: &[Source]) -> Option<String> {
    let mut versions: Vec<&str> = sources
        .iter()
        .filter_map(|source| source.version.as_deref())
        .collect();
    versions.sort_unstable();
    versions.dedup();
    match versions.as_slice() {
        [] => None,
        [single] => Some((*single).to_string()),
        _ => Some("multiple".to_string()),
    }
}

pub(super) fn evidence(sources: &[Source]) -> String {
    let Some(first) = sources.first() else {
        return String::new();
    };
    if sources.len() == 1 {
        first.path.clone()
    } else {
        format!("{} (+{} more)", first.path, sources.len() - 1)
    }
}

pub(super) fn value(
    items: &[(&'static Definition, Vec<Source>)],
    scanned: usize,
    manifests: usize,
) -> Value {
    json!({
        "scanned": scanned,
        "manifests": manifests,
        "count": items.len(),
        "frameworks": items
            .iter()
            .map(|(definition, sources)| {
                json!({
                    "name": definition.name,
                    "key": definition.key,
                    "kind": definition.kind.key(),
                    "glyph": definition.glyph().to_string(),
                    "version": version_of(sources),
                    "sources": sources
                        .iter()
                        .map(|source| {
                            json!({
                                "path": source.path,
                                "kind": source.kind.key(),
                                "version": source.version,
                            })
                        })
                        .collect::<Vec<_>>(),
                })
            })
            .collect::<Vec<_>>(),
    })
}
