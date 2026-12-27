mod help;
use help::{USAGE, help};
mod options;

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use xfetch_layer_api::LayerCommand;

use dirrs::{
    Connectors, Entry, EntryKind, Metadata, Options as ScanOptions, RenderOptions, ScanError, Stats,
    Tree, Truncation, format_size, render_text_with, scan, visit,
};

use crate::features::project::languages;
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
    let scan_options = scan_options(&options);
    let output = if options.jsonl {
        stream_jsonl(&root, &scan_options, &options)?
    } else if options.all && !options.json && !options.size {
        stream_text(&root, &scan_options, &options)?
    } else {
        let tree = scan(&root, &scan_options).map_err(|error| format!("{error}\n\n{}", help()))?;
        if options.json {
            to_json(&value(&tree, &options))?
        } else {
            text(&tree, &options)
        }
    };
    Ok(FeatureResult::ok(output))
}

fn scan_options(options: &Options) -> ScanOptions {
    let skip_dirs = if options.all || options.no_ignore {
        Vec::new()
    } else {
        SKIP_DIRS.iter().map(|name| (*name).to_string()).collect()
    };
    let max_entries = if options.all && !options.limit_explicit {
        None
    } else {
        Some(options.limit)
    };
    let max_depth = if options.max_depth.is_some() {
        options.max_depth
    } else if options.all {
        None
    } else {
        Some(dirrs::MAX_DEPTH)
    };
    ScanOptions {
        hidden: options.all || options.hidden,
        dirs_only: options.dirs_only,
        include_sizes: options.size,
        include_metadata: options.metadata || options.details,
        max_entries,
        max_files: options.max_files,
        max_depth,
        skip_dirs,
        include_extensions: options.include_extensions.clone(),
        exclude_extensions: options.exclude_extensions.clone(),
        include_names: options.include_names.clone(),
        exclude_names: options.exclude_names.clone(),
        min_size: options.min_size,
        max_size: options.max_size,
        sort: options.sort,
        dirs_first: options.dirs_first,
        follow_symlinks: options.follow_symlinks,
    }
}

fn stream_text(
    root: &Path,
    scan_options: &ScanOptions,
    options: &Options,
) -> Result<String, String> {
    let branch = if options.glyphs { "├── " } else { "|-- " };
    let last = if options.glyphs { "└── " } else { "`-- " };
    let vertical = if options.glyphs { "│   " } else { "|   " };
    let space = "    ";
    let mut output = String::new();
    if options.show_root {
        output.push_str(
            &options
                .root_label
                .clone()
                .unwrap_or_else(|| root.display().to_string()),
        );
    }
    let mut metadata_lines = Vec::new();
    let summary = visit(root, scan_options, |entry| {
        if !output.is_empty() {
            output.push('\n');
        }
        for ancestor_last in entry.ancestors_last {
            output.push_str(if *ancestor_last { space } else { vertical });
        }
        output.push_str(if entry.is_last { last } else { branch });
        if show_icons(options) {
            let (glyph, _) = icon_for(entry.path, entry.kind);
            output.push(glyph);
            output.push(' ');
        }
        output.push_str(entry.name);
        append_entry_suffix(
            &mut output,
            entry.kind,
            entry.size,
            entry.metadata,
            entry.target,
            options,
        );
        if options.metadata
            && let Some(metadata) = entry.metadata
        {
            metadata_lines.push(format!(
                "{}: {}",
                entry.relative,
                metadata_text(metadata)
            ));
        }
    })
    .map_err(|error| format!("{error}\n\n{}", help()))?;
    if summary.truncated {
        output.push_str(&format!("\n... truncated at {} entries", summary.count));
    }
    if options.stats {
        append_stats(&mut output, &summary.stats);
    }
    if options.metadata {
        append_metadata(&mut output, summary.metadata.as_ref(), &metadata_lines);
    }
    append_errors(&mut output, &summary.errors);
    Ok(output)
}

fn text(tree: &Tree, options: &Options) -> String {
    let mut output = if show_icons(options) || options.details {
        render_custom_tree(tree, options)
    } else {
        render_text_with(
            tree,
            &RenderOptions {
                connectors: connectors(options),
                root_label: options.root_label.clone(),
                show_root: options.show_root,
                show_sizes: options.size,
                size_format: options.size_format,
                dirs_first: options.dirs_first,
            },
        )
    };
    if options.stats {
        append_stats(&mut output, &tree.stats());
    }
    if options.metadata {
        append_metadata(
            &mut output,
            tree.metadata.as_ref(),
            &metadata_lines(&tree.entries),
        );
    }
    append_errors(&mut output, &tree.errors);
    output
}

fn connectors(options: &Options) -> Connectors {
    if options.glyphs {
        Connectors::Unicode
    } else {
        Connectors::Ascii
    }
}

fn show_icons(options: &Options) -> bool {
    options.icons && options.glyphs
}

fn render_custom_tree(tree: &Tree, options: &Options) -> String {
    let branch = if options.glyphs { "├── " } else { "|-- " };
    let last = if options.glyphs { "└── " } else { "`-- " };
    let vertical = if options.glyphs { "│   " } else { "|   " };
    let space = "    ";
    let mut output = String::new();
    if options.show_root {
        output.push_str(
            &options
                .root_label
                .clone()
                .unwrap_or_else(|| tree.root.display().to_string()),
        );
    }
    render_custom_entries(
        &tree.entries,
        "",
        branch,
        last,
        vertical,
        space,
        options,
        &mut output,
    );
    if !options.show_root && output.starts_with('\n') {
        output.remove(0);
    }
    if tree.truncated {
        output.push_str(&format!("\n... truncated at {} entries", tree.count));
    }
    output
}

#[allow(clippy::too_many_arguments)]
fn render_custom_entries(
    entries: &[Entry],
    prefix: &str,
    branch: &str,
    last: &str,
    vertical: &str,
    space: &str,
    options: &Options,
    output: &mut String,
) {
    for (index, entry) in entries.iter().enumerate() {
        let is_last = index + 1 == entries.len();
        output.push('\n');
        output.push_str(prefix);
        output.push_str(if is_last { last } else { branch });
        if show_icons(options) {
            let (glyph, _) = icon_for(&entry.path, entry.kind);
            output.push(glyph);
            output.push(' ');
        }
        output.push_str(&entry.name);
        append_entry_suffix(
            output,
            entry.kind,
            entry.size,
            entry.metadata.as_ref(),
            entry.target.as_deref(),
            options,
        );
        if !entry.children.is_empty() {
            let child_prefix = if is_last {
                format!("{prefix}{space}")
            } else {
                format!("{prefix}{vertical}")
            };
            render_custom_entries(
                &entry.children,
                &child_prefix,
                branch,
                last,
                vertical,
                space,
                options,
                output,
            );
        }
    }
}

fn icon_for(path: &Path, kind: EntryKind) -> (char, Option<&'static str>) {
    match kind {
        EntryKind::Directory => ('\u{f07b}', None),
        EntryKind::Symlink => ('\u{f0c1}', None),
        EntryKind::File => match languages::icon_for_path(path) {
            Some((glyph, key)) => (glyph, Some(key)),
            None => ('\u{f15b}', None),
        },
    }
}

fn append_entry_suffix(
    output: &mut String,
    kind: EntryKind,
    size: Option<u64>,
    metadata: Option<&Metadata>,
    target: Option<&Path>,
    options: &Options,
) {
    if let Some(target) = target {
        output.push_str(&format!(" -> {}", target.display()));
    }
    if options.details {
        let displayed_size = if options.size {
            size.or_else(|| metadata.map(|metadata| metadata.len))
        } else {
            metadata.map(|metadata| metadata.len)
        };
        let modified = metadata
            .map(|metadata| format_timestamp(metadata.modified))
            .unwrap_or_else(|| "-".to_string());
        let mode = metadata
            .map(|metadata| if metadata.readonly { "ro" } else { "rw" })
            .unwrap_or("-");
        output.push_str(&format!(
            "  ({}, {}, {}, {})",
            kind.as_str(),
            displayed_size
                .map(|size| format_size(size, options.size_format))
                .unwrap_or_else(|| "-".to_string()),
            modified,
            mode
        ));
    } else if options.size && let Some(size) = size {
        output.push_str(&format!(
            "  ({})",
            format_size(size, options.size_format)
        ));
    }
}

fn append_stats(output: &mut String, stats: &Stats) {
    output.push_str(&format!(
        "\nstats: {} file(s), {} dir(s), {} symlink(s)",
        stats.files, stats.directories, stats.symlinks
    ));
    if let Some(bytes) = stats.bytes {
        output.push_str(&format!(", {bytes} byte(s)"));
    }
}

fn append_metadata(output: &mut String, root: Option<&Metadata>, lines: &[String]) {
    output.push_str("\nmetadata:");
    if let Some(metadata) = root {
        output.push_str(&format!("\n  .: {}", metadata_text(metadata)));
    }
    for line in lines {
        output.push_str("\n  ");
        output.push_str(line);
    }
}

fn append_errors(output: &mut String, errors: &[ScanError]) {
    if errors.is_empty() {
        return;
    }
    output.push_str("\nerrors:");
    for error in errors {
        output.push_str(&format!(
            "\n  {}: {}",
            error.path.display(),
            error.message
        ));
    }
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

fn format_timestamp(time: Option<SystemTime>) -> String {
    match unix_seconds(time) {
        Some(seconds) => format_unix_utc(seconds),
        None => "-".to_string(),
    }
}

fn format_unix_utc(seconds: u64) -> String {
    let days = (seconds / 86_400) as i64;
    let time = seconds % 86_400;
    let hour = time / 3_600;
    let minute = (time % 3_600) / 60;
    let second = time % 60;
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}Z")
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (
        year + if month <= 2 { 1 } else { 0 },
        month as u32,
        day as u32,
    )
}

fn stream_jsonl(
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

fn append_jsonl_entries(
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
fn jsonl_entry_value(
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

fn push_jsonl_line(output: &mut String, value: &Value) {
    if let Ok(line) = serde_json::to_string(value) {
        output.push_str(&line);
        output.push('\n');
    }
}

fn errors_value(errors: &[ScanError]) -> Vec<Value> {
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

fn stats_value(stats: Stats) -> Value {
    json!({
        "files": stats.files,
        "directories": stats.directories,
        "symlinks": stats.symlinks,
        "bytes": stats.bytes,
    })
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

fn value(tree: &Tree, options: &Options) -> Value {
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

#[cfg(test)]
mod tests;
