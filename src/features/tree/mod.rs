mod help;
use help::{USAGE, help};
mod options;

use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use xfetch_layer_api::LayerCommand;

use dirrs::{Connectors, Entry, Metadata, Options as ScanOptions, Tree, render_text, scan};

use crate::features::project::walk::SKIP_DIRS;
use crate::features::util::is_help;
use crate::features::{FeatureResult, to_json, util};

use super::feature::Feature;
use options::Options;

pub(crate) struct TreeFeature;

pub(crate) static FEATURE: TreeFeature = TreeFeature;

impl Feature for TreeFeature {
    fn name(&self) -> &'static str {
        "tree"
    }

    fn summary(&self) -> &'static str {
        "Display a directory tree"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "dev tree".to_string(),
            description: self.summary().to_string(),
            usage: USAGE.to_string(),
        }
    }
}

fn execute(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    if args.iter().any(|arg| is_help(arg)) {
        return Ok(FeatureResult::ok(help()));
    }
    let Some(options) = options::parse(args)? else {
        return Ok(FeatureResult::ok(help()));
    };
    let root = match &options.path {
        Some(path) => util::resolve(cwd, path),
        None => util::project_root(cwd)?,
    };
    let scan_options = ScanOptions {
        hidden: options.hidden,
        dirs_only: options.dirs_only,
        include_sizes: options.size,
        include_metadata: options.metadata,
        max_entries: Some(options.limit),
        skip_dirs: SKIP_DIRS.iter().map(|name| (*name).to_string()).collect(),
    };
    let tree = scan(&root, &scan_options).map_err(|error| format!("{error}\n\n{}", help()))?;
    let output = if options.json {
        to_json(&value(&tree, options.stats))?
    } else {
        text(&tree, &options)
    };
    Ok(FeatureResult::ok(output))
}

fn text(tree: &Tree, options: &Options) -> String {
    let connectors = if options.glyphs {
        Connectors::Unicode
    } else {
        Connectors::Ascii
    };
    let mut output = render_text(tree, connectors);
    if options.stats {
        let stats = tree.stats();
        output.push_str(&format!(
            "\nstats: {} file(s), {} dir(s), {} symlink(s)",
            stats.files, stats.directories, stats.symlinks
        ));
        if let Some(bytes) = stats.bytes {
            output.push_str(&format!(", {bytes} byte(s)"));
        }
    }
    if options.metadata {
        output.push_str("\nmetadata:");
        if let Some(metadata) = &tree.metadata {
            output.push_str(&format!("\n  .: {}", metadata_text(metadata)));
        }
        for line in metadata_lines(&tree.entries) {
            output.push_str("\n  ");
            output.push_str(&line);
        }
    }
    if !tree.errors.is_empty() {
        output.push_str("\nerrors:");
        for error in &tree.errors {
            output.push_str(&format!(
                "\n  {}: {}",
                error.path.display(),
                error.message
            ));
        }
    }
    output
}

fn metadata_lines(entries: &[Entry]) -> Vec<String> {
    let mut lines = Vec::new();
    for entry in entries {
        if let Some(metadata) = &entry.metadata {
            lines.push(format!(
                "{}: {}",
                entry.relative,
                metadata_text(metadata)
            ));
        }
        lines.extend(metadata_lines(&entry.children));
    }
    lines
}

fn metadata_text(metadata: &Metadata) -> String {
    format!(
        "len={} readonly={} modified={} accessed={} created={}",
        metadata.len,
        metadata.readonly,
        timestamp_text(metadata.modified),
        timestamp_text(metadata.accessed),
        timestamp_text(metadata.created),
    )
}

fn timestamp_text(time: Option<SystemTime>) -> String {
    match unix_seconds(time) {
        Some(seconds) => seconds.to_string(),
        None => "null".to_string(),
    }
}

fn unix_seconds(time: Option<SystemTime>) -> Option<u64> {
    time.and_then(|value| value.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_secs())
}

fn metadata_value(metadata: &Metadata) -> Value {
    json!({
        "len": metadata.len,
        "readonly": metadata.readonly,
        "modified": unix_seconds(metadata.modified),
        "accessed": unix_seconds(metadata.accessed),
        "created": unix_seconds(metadata.created),
    })
}

fn value(tree: &Tree, include_stats: bool) -> Value {
    let mut value = json!({
        "path": tree.root.display().to_string(),
        "entries": tree.count,
        "truncated": tree.truncated,
        "tree": tree.entries.iter().map(entry_value).collect::<Vec<_>>(),
        "errors": tree
            .errors
            .iter()
            .map(|error| json!({
                "path": error.path.display().to_string(),
                "kind": format!("{:?}", error.kind),
                "message": error.message,
            }))
            .collect::<Vec<_>>(),
    });
    if let Some(metadata) = &tree.metadata {
        value["metadata"] = metadata_value(metadata);
    }
    if include_stats {
        let stats = tree.stats();
        value["stats"] = json!({
            "files": stats.files,
            "directories": stats.directories,
            "symlinks": stats.symlinks,
            "bytes": stats.bytes,
        });
    }
    value
}

fn entry_value(entry: &Entry) -> Value {
    let mut value = json!({
        "name": entry.name,
        "path": entry.relative,
        "kind": entry.kind.as_str(),
    });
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
                .map(entry_value)
                .collect::<Vec<_>>()
        );
    }
    value
}

#[cfg(test)]
mod tests;
