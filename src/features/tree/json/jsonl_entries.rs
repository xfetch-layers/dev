use std::path::Path;

use dirrs::{Entry, EntryKind, Metadata};
use serde_json::{Value, json};

use super::super::display::{icon_for, show_icons};
use super::super::options::Options;
use super::shared::{metadata_value, push_jsonl_line};

pub(super) fn append_jsonl_entries(
    entries: &[Entry],
    depth: usize,
    options: &Options,
    output: &mut String,
) {
    for entry in entries {
        let value = jsonl_entry_value(
            &entry.name,
            &entry.path,
            &entry.relative,
            entry.kind,
            depth,
            entry.size,
            entry.metadata.as_ref(),
            entry.target.as_deref(),
            options,
        );
        push_jsonl_line(output, &value);
        append_jsonl_entries(&entry.children, depth + 1, options, output);
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn jsonl_entry_value(
    name: &str,
    path: &Path,
    relative: &str,
    kind: EntryKind,
    depth: usize,
    size: Option<u64>,
    metadata: Option<&Metadata>,
    target: Option<&Path>,
    options: &Options,
) -> Value {
    let mut value = json!({
        "record": "entry",
        "name": name,
        "path": relative,
        "kind": kind.as_str(),
        "depth": depth,
    });
    if show_icons(options) {
        let (glyph, language) = icon_for(path, kind);
        value["glyph"] = json!(glyph.to_string());
        if let Some(language) = language {
            value["language"] = json!(language);
        }
    }
    if let Some(size) = size {
        value["size"] = json!(size);
    }
    if let Some(metadata) = metadata {
        value["metadata"] = metadata_value(metadata);
    }
    if let Some(target) = target {
        value["target"] = json!(target.display().to_string());
    }
    value
}
