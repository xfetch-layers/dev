use dirrs::{Entry, Tree};

use super::super::display::{append_entry_suffix, icon_for, show_icons};
use super::super::options::Options;

pub(super) fn render_custom_tree(tree: &Tree, options: &Options) -> String {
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
