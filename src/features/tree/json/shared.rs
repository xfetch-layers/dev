use dirrs::{Metadata, ScanError, Stats};
use serde_json::{Value, json};

use super::super::time::unix_seconds;

pub(super) fn push_jsonl_line(output: &mut String, value: &Value) {
    if let Ok(line) = serde_json::to_string(value) {
        output.push_str(&line);
        output.push('\n');
    }
}

pub(super) fn errors_value(errors: &[ScanError]) -> Vec<Value> {
    errors
        .iter()
        .map(|error| {
            json!({
                "path": error.path.display().to_string(),
                "kind": format!("{:?}", error.kind),
                "message": error.message,
            })
        })
        .collect()
}

pub(super) fn stats_value(stats: Stats) -> Value {
    json!({
        "files": stats.files,
        "directories": stats.directories,
        "symlinks": stats.symlinks,
        "bytes": stats.bytes,
    })
}

pub(super) fn metadata_value(metadata: &Metadata) -> Value {
    json!({
        "len": metadata.len,
        "readonly": metadata.readonly,
        "modified": unix_seconds(metadata.modified),
        "accessed": unix_seconds(metadata.accessed),
        "created": unix_seconds(metadata.created),
    })
}
