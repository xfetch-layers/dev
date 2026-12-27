mod jsonl;
mod jsonl_entries;
mod shared;

use serde_json::{Value, json};

use dirrs::Entry;

use super::display::{icon_for, show_icons};
use super::options::Options;

pub(super) use jsonl::stream_jsonl;
use shared::{errors_value, metadata_value, stats_value};

pub(super) fn value(tree: &dirrs::Tree, options: &Options) -> Value {
    let mut value = json!({
        "path": tree.root.display().to_string(),
        "entries": tree.count,
        "truncated": tree.truncated,
        "truncated_by": tree.truncated_by.map(|reason| reason.as_str()),
        "tree": tree
            .entries
            .iter()
            .map(|entry| entry_value(entry, options))
            .collect::<Vec<_>>(),
        "errors": errors_value(&tree.errors),
    });
    if let Some(metadata) = &tree.metadata {
        value["metadata"] = metadata_value(metadata);
    }
    if options.stats {
        value["stats"] = stats_value(tree.stats());
    }
    value
}

fn entry_value(entry: &Entry, options: &Options) -> Value {
    let mut value = json!({
        "name": entry.name,
        "path": entry.relative,
        "kind": entry.kind.as_str(),
    });
    if show_icons(options) {
        let (glyph, language) = icon_for(&entry.path, entry.kind);
        value["glyph"] = json!(glyph.to_string());
        if let Some(language) = language {
            value["language"] = json!(language);
        }
    }
    if let Some(size) = entry.size {
        value["size"] = json!(size);
    }
    if let Some(metadata) = &entry.metadata {
        value["metadata"] = metadata_value(metadata);
    }
    if let Some(target) = &entry.target {
        value["target"] = json!(target.display().to_string());
    }
    if entry.is_dir() {
        value["children"] = json!(
            entry
                .children
                .iter()
                .map(|child| entry_value(child, options))
                .collect::<Vec<_>>()
        );
    }
    value
}
