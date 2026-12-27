use dirrs::Options as ScanOptions;

use crate::features::project::walk::SKIP_DIRS;

use super::options::Options;

pub(super) fn scan_options(options: &Options) -> ScanOptions {
    let skip_dirs = if options.all || options.no_ignore {
        Vec::new()
    } else {
        SKIP_DIRS.iter().map(|name| (*name).to_string()).collect()
    };
    let max_entries = options.limit;
    let max_depth = options.max_depth;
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
