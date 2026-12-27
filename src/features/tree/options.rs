use dirrs::{SizeFormat, SortBy};

use super::help::help;
use crate::features::util;

pub(super) const DEFAULT_LIMIT: usize = 500;
pub(super) const MAX_ENTRIES: usize = 1000;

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
    pub(super) limit: usize,
    pub(super) limit_explicit: bool,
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

pub(super) fn parse(args: &[String]) -> Result<Option<Options>, String> {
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
        limit: DEFAULT_LIMIT,
        limit_explicit: false,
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
        match arg {
            "--json" => options.json = true,
            "--jsonl" | "--ndjson" => options.jsonl = true,
            "-l" | "--details" | "--info" => options.details = true,
            "--glyphs" => options.glyphs = true,
            "--no-glyphs" | "--ascii" => options.glyphs = false,
            "--icons" => options.icons = true,
            "--all" | "--unlimited" => {
                options.all = true;
                options.hidden = true;
                options.icons = true;
            }
            "-a" | "--hidden" => options.hidden = true,
            "-d" | "--dirs-only" => options.dirs_only = true,
            "--size" => options.size = true,
            "--metadata" => options.metadata = true,
            "--stats" => options.stats = true,
            "--no-ignore" => options.no_ignore = true,
            "--dirs-first" => options.dirs_first = true,
            "--follow-symlinks" => options.follow_symlinks = true,
            "--no-root" => options.show_root = false,
            "--limit" => {
                let value = next_value(args, &mut index, "--limit")?;
                options.limit = parse_limit(&value)?;
                options.limit_explicit = true;
            }
            value if value.starts_with("--limit=") => {
                options.limit = parse_limit(&value["--limit=".len()..])?;
                options.limit_explicit = true;
            }
            "--max-files" => {
                let value = next_value(args, &mut index, "--max-files")?;
                options.max_files = Some(parse_usize("--max-files", &value)?);
            }
            value if value.starts_with("--max-files=") => {
                options.max_files =
                    Some(parse_usize("--max-files", &value["--max-files=".len()..])?);
            }
            "--max-depth" => {
                let value = next_value(args, &mut index, "--max-depth")?;
                options.max_depth = Some(parse_usize("--max-depth", &value)?);
            }
            value if value.starts_with("--max-depth=") => {
                options.max_depth =
                    Some(parse_usize("--max-depth", &value["--max-depth=".len()..])?);
            }
            "--ext" | "--extension" => {
                let value = next_value(args, &mut index, arg)?;
                extend_list(&mut options.include_extensions, &value);
            }
            value if value.starts_with("--ext=") => {
                extend_list(&mut options.include_extensions, &value["--ext=".len()..]);
            }
            value if value.starts_with("--extension=") => {
                extend_list(
                    &mut options.include_extensions,
                    &value["--extension=".len()..],
                );
            }
            "--exclude-ext" => {
                let value = next_value(args, &mut index, "--exclude-ext")?;
                extend_list(&mut options.exclude_extensions, &value);
            }
            value if value.starts_with("--exclude-ext=") => {
                extend_list(
                    &mut options.exclude_extensions,
                    &value["--exclude-ext=".len()..],
                );
            }
            "--include" => {
                let value = next_value(args, &mut index, "--include")?;
                options.include_names.push(value);
            }
            value if value.starts_with("--include=") => {
                options
                    .include_names
                    .push(value["--include=".len()..].to_string());
            }
            "--exclude" => {
                let value = next_value(args, &mut index, "--exclude")?;
                options.exclude_names.push(value);
            }
            value if value.starts_with("--exclude=") => {
                options
                    .exclude_names
                    .push(value["--exclude=".len()..].to_string());
            }
            "--min-size" => {
                let value = next_value(args, &mut index, "--min-size")?;
                options.min_size = Some(parse_byte_size("--min-size", &value)?);
            }
            value if value.starts_with("--min-size=") => {
                options.min_size =
                    Some(parse_byte_size("--min-size", &value["--min-size=".len()..])?);
            }
            "--max-size" => {
                let value = next_value(args, &mut index, "--max-size")?;
                options.max_size = Some(parse_byte_size("--max-size", &value)?);
            }
            value if value.starts_with("--max-size=") => {
                options.max_size =
                    Some(parse_byte_size("--max-size", &value["--max-size=".len()..])?);
            }
            "--sort" => {
                let value = next_value(args, &mut index, "--sort")?;
                options.sort = parse_sort(&value)?;
            }
            value if value.starts_with("--sort=") => {
                options.sort = parse_sort(&value["--sort=".len()..])?;
            }
            "--root-label" => {
                let value = next_value(args, &mut index, "--root-label")?;
                options.root_label = Some(value);
            }
            value if value.starts_with("--root-label=") => {
                options.root_label = Some(value["--root-label=".len()..].to_string());
            }
            "--size-format" => {
                let value = next_value(args, &mut index, "--size-format")?;
                options.size_format = parse_size_format(&value)?;
            }
            value if value.starts_with("--size-format=") => {
                options.size_format = parse_size_format(&value["--size-format=".len()..])?;
            }
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{}", help()));
            }
            value => {
                if options.path.is_some() {
                    return Err(format!("only one path is accepted\n\n{}", help()));
                }
                options.path = Some(value.to_string());
            }
        }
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

fn next_value(args: &[String], index: &mut usize, flag: &str) -> Result<String, String> {
    *index += 1;
    args.get(*index)
        .cloned()
        .ok_or_else(|| format!("{flag} needs a value\n\n{}", help()))
}

fn extend_list(target: &mut Vec<String>, value: &str) {
    target.extend(
        value
            .split(',')
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .map(str::to_string),
    );
}

fn parse_limit(value: &str) -> Result<usize, String> {
    let limit = parse_usize("--limit", value)?;
    Ok(limit.min(MAX_ENTRIES))
}

fn parse_usize(flag: &str, value: &str) -> Result<usize, String> {
    value
        .parse()
        .map_err(|_| format!("invalid {flag} '{value}'\n\n{}", help()))
}

fn parse_sort(value: &str) -> Result<SortBy, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "name" => Ok(SortBy::Name),
        "size" => Ok(SortBy::Size),
        "modified" | "mtime" => Ok(SortBy::Modified),
        _ => Err(format!("invalid --sort '{value}'\n\n{}", help())),
    }
}

fn parse_size_format(value: &str) -> Result<SizeFormat, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "human" => Ok(SizeFormat::Human),
        "bytes" | "raw" => Ok(SizeFormat::Bytes),
        _ => Err(format!("invalid --size-format '{value}'\n\n{}", help())),
    }
}

fn parse_byte_size(flag: &str, value: &str) -> Result<u64, String> {
    let value = value.trim();
    if value.is_empty() {
        return Err(format!("invalid {flag} '{value}'\n\n{}", help()));
    }
    let split = value
        .find(|character: char| !character.is_ascii_digit())
        .unwrap_or(value.len());
    let digits = &value[..split];
    if digits.is_empty() {
        return Err(format!("invalid {flag} '{value}'\n\n{}", help()));
    }
    let number: u64 = digits
        .parse()
        .map_err(|_| format!("invalid {flag} '{value}'\n\n{}", help()))?;
    let suffix = value[split..].trim().to_ascii_lowercase();
    let multiplier = match suffix.as_str() {
        "" | "b" => 1u64,
        "k" | "kb" | "kib" => 1024,
        "m" | "mb" | "mib" => 1024 * 1024,
        "g" | "gb" | "gib" => 1024 * 1024 * 1024,
        "t" | "tb" | "tib" => 1024 * 1024 * 1024 * 1024,
        _ => return Err(format!("invalid {flag} '{value}'\n\n{}", help())),
    };
    number
        .checked_mul(multiplier)
        .ok_or_else(|| format!("invalid {flag} '{value}'\n\n{}", help()))
}
