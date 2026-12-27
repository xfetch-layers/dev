mod custom;
mod stream;

use dirrs::{Connectors, RenderOptions, Tree, render_text_with};

use super::display::show_icons;
use super::options::Options;
use super::summary::{append_errors, append_metadata, append_stats, metadata_lines};

pub(super) use stream::stream_text;

pub(super) fn render(tree: &Tree, options: &Options) -> String {
    let mut output = if show_icons(options) || options.details {
        custom::render_custom_tree(tree, options)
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
