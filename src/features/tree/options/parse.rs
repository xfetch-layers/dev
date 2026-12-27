use dirrs::{SizeFormat, SortBy};

use super::super::help::help;
use super::super::super::util;
use super::display_options::parse_display_options;
use super::filters::parse_filters;
use super::flags::parse_flag;
use super::traversal::parse_traversal;
use super::Options;

pub(in crate::features::tree) fn parse(args: &[String]) -> Result<Option<Options>, String> {
    if args.iter().any(|arg| util::is_help(arg)) {
        return Ok(None);
    }
    let mut options = Options {
        json: false,
        jsonl: false,
        glyphs: true,
        icons: false,
        details: false,
        all: false,
        hidden: false,
        dirs_only: false,
        size: false,
        metadata: false,
        stats: false,
        limit: None,
        max_files: None,
        max_depth: None,
        no_ignore: false,
        include_extensions: Vec::new(),
        exclude_extensions: Vec::new(),
        include_names: Vec::new(),
        exclude_names: Vec::new(),
        min_size: None,
        max_size: None,
        sort: SortBy::Name,
        dirs_first: false,
        follow_symlinks: false,
        root_label: None,
        show_root: true,
        size_format: SizeFormat::Human,
        path: None,
    };
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        if parse_flag(arg, &mut options) {
            index += 1;
            continue;
        }
        if parse_traversal(args, &mut index, arg, &mut options)?
            || parse_filters(args, &mut index, arg, &mut options)?
            || parse_display_options(args, &mut index, arg, &mut options)?
        {
            index += 1;
            continue;
        }
        if arg.starts_with('-') {
            return Err(format!("unknown argument '{arg}'\n\n{}", help()));
        }
        if options.path.is_some() {
            return Err(format!("only one path is accepted\n\n{}", help()));
        }
        options.path = Some(arg.to_string());
        index += 1;
    }
    if let (Some(minimum), Some(maximum)) = (options.min_size, options.max_size)
        && minimum > maximum
    {
        return Err(format!("--min-size exceeds --max-size\n\n{}", help()));
    }
    if options.json && options.jsonl {
        return Err(format!("--json and --jsonl cannot be combined\n\n{}", help()));
    }
    Ok(Some(options))
}
