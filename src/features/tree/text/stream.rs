use std::path::Path;

use dirrs::{Options as ScanOptions, visit};

use super::super::display::{append_entry_suffix, icon_for, show_icons};
use super::super::help::help;
use super::super::options::Options;
use super::super::summary::{append_errors, append_metadata, append_stats, metadata_text};

pub(in crate::features::tree) fn stream_text(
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
