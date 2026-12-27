use std::path::Path;

use dirrs::{
    Metadata, Options as ScanOptions, ScanError, Stats, Truncation, scan, visit,
};
use serde_json::json;

use super::jsonl_entries::{append_jsonl_entries, jsonl_entry_value};
use super::shared::{errors_value, metadata_value, push_jsonl_line, stats_value};
use super::super::help::help;
use super::super::options::Options;

pub(in crate::features::tree) fn stream_jsonl(
    root: &Path,
    scan_options: &ScanOptions,
    options: &Options,
) -> Result<String, String> {
    let mut output = String::new();
    if options.size {
        let tree = scan(root, scan_options).map_err(|error| format!("{error}\n\n{}", help()))?;
        append_jsonl_entries(&tree.entries, 1, options, &mut output);
        append_jsonl_summary(
            &mut output,
            &tree.root,
            tree.count,
            tree.truncated,
            tree.truncated_by,
            tree.metadata.as_ref(),
            options.stats.then(|| tree.stats()),
            &tree.errors,
        );
    } else {
        let summary = visit(root, scan_options, |entry| {
            let value = jsonl_entry_value(
                entry.name,
                entry.path,
                entry.relative,
                entry.kind,
                entry.depth,
                entry.size,
                entry.metadata,
                entry.target,
                options,
            );
            push_jsonl_line(&mut output, &value);
        })
        .map_err(|error| format!("{error}\n\n{}", help()))?;
        append_jsonl_summary(
            &mut output,
            root,
            summary.count,
            summary.truncated,
            summary.truncated_by,
            summary.metadata.as_ref(),
            options.stats.then_some(summary.stats),
            &summary.errors,
        );
    }
    Ok(output)
}

#[allow(clippy::too_many_arguments)]
fn append_jsonl_summary(
    output: &mut String,
    root: &Path,
    count: usize,
    truncated: bool,
    truncated_by: Option<Truncation>,
    metadata: Option<&Metadata>,
    stats: Option<Stats>,
    errors: &[ScanError],
) {
    let mut value = json!({
        "record": "summary",
        "path": root.display().to_string(),
        "entries": count,
        "truncated": truncated,
        "truncated_by": truncated_by.map(|reason| reason.as_str()),
        "errors": errors_value(errors),
    });
    if let Some(stats) = stats {
        value["stats"] = stats_value(stats);
    }
    if let Some(metadata) = metadata {
        value["metadata"] = metadata_value(metadata);
    }
    push_jsonl_line(output, &value);
}
