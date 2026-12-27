use dirrs::{SizeFormat, SortBy};

mod display_options;
mod filters;
mod flags;
mod parse;
mod traversal;
mod values;

pub(super) use parse::parse;

pub(super) struct Options {
    pub(super) json: bool,
    pub(super) jsonl: bool,
    pub(super) glyphs: bool,
    pub(super) icons: bool,
    pub(super) details: bool,
    pub(super) all: bool,
    pub(super) hidden: bool,
    pub(super) dirs_only: bool,
    pub(super) size: bool,
    pub(super) metadata: bool,
    pub(super) stats: bool,
    pub(super) limit: Option<usize>,
    pub(super) max_files: Option<usize>,
    pub(super) max_depth: Option<usize>,
    pub(super) no_ignore: bool,
    pub(super) include_extensions: Vec<String>,
    pub(super) exclude_extensions: Vec<String>,
    pub(super) include_names: Vec<String>,
    pub(super) exclude_names: Vec<String>,
    pub(super) min_size: Option<u64>,
    pub(super) max_size: Option<u64>,
    pub(super) sort: SortBy,
    pub(super) dirs_first: bool,
    pub(super) follow_symlinks: bool,
    pub(super) root_label: Option<String>,
    pub(super) show_root: bool,
    pub(super) size_format: SizeFormat,
    pub(super) path: Option<String>,
}
