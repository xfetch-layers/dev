use serde_json::{Value, json};

use super::catalog::Definition;
use super::scan::Source;

fn version_of(sources: &[Source]) -> Option<String> {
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

fn evidence(sources: &[Source]) -> String {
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

pub(super) fn text(
    items: &[(&'static Definition, Vec<Source>)],
    scanned: usize,
    manifests: usize,
    glyphs: bool,
) -> String {
    if items.is_empty() {
        return format!("no frameworks detected ({scanned} files scanned)");
    }
    let name_width = items
        .iter()
        .map(|(definition, _)| definition.name.chars().count())
        .max()
        .unwrap_or(0);
    let kind_width = items
        .iter()
        .map(|(definition, _)| definition.kind.key().len())
        .max()
        .unwrap_or(0);
    let version_width = items
        .iter()
        .map(|(_, sources)| {
            version_of(sources)
                .map(|version| version.chars().count())
                .unwrap_or(1)
        })
        .max()
        .unwrap_or(1);
    let mut output = format!(
        "{} framework(s) in {manifests} manifest(s)  ({scanned} files scanned)\n\n",
        items.len(),
    );
    for (definition, sources) in items {
        let prefix = if glyphs {
            format!("{} ", definition.glyph())
        } else {
            String::new()
        };
        let version = version_of(sources).unwrap_or_else(|| "-".to_string());
        output.push_str(&format!(
            "{prefix}{:<name_width$}  {:<kind_width$}  {:<version_width$}  {}\n",
            definition.name,
            definition.kind.key(),
            version,
            evidence(sources),
            name_width = name_width,
            kind_width = kind_width,
            version_width = version_width,
        ));
    }
    let length = output.trim_end().len();
    output.truncate(length);
    output
}
