use std::path::Path;

use dirrs::{EntryKind, Metadata, format_size};

use crate::features::project::languages;

use super::options::Options;
use super::time::format_timestamp;

pub(super) fn show_icons(options: &Options) -> bool {
    options.icons && options.glyphs
}

pub(super) fn icon_for(path: &Path, kind: EntryKind) -> (char, Option<&'static str>) {
    match kind {
        EntryKind::Directory => ('\u{f07b}', None),
        EntryKind::Symlink => ('\u{f0c1}', None),
        EntryKind::File => match languages::icon_for_path(path) {
            Some((glyph, key)) => (glyph, Some(key)),
            None => ('\u{f15b}', None),
        },
    }
}

pub(super) fn append_entry_suffix(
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
