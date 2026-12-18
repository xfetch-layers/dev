mod help;
mod render;
mod syntax;

use std::path::{Path, PathBuf};

use reviewers::{CommentSyntax, Counts};

use crate::features::project::languages::classify::language_for;
use crate::features::project::languages::language::Language;
use crate::features::project::walk::{MAX_WALK_DEPTH, MAX_WALK_FILES, relative_path, walk};
use crate::features::util;
use crate::features::{FeatureResult, to_json};
use help::help;
use render::{text, value};
use syntax::syntax_for;

const MAX_LINE_FILE_BYTES: u64 = 1024 * 1024;
const MAX_TOTAL_LINE_BYTES: u64 = 64 * 1024 * 1024;
const DEFAULT_LIMIT: usize = 200;
const MAX_LIMIT: usize = 500;

struct Options {
    json: bool,
    all: bool,
    total: bool,
    languages: Vec<Language>,
    limit: usize,
    path: Option<String>,
}

pub(crate) struct FileCount {
    pub(super) path: String,
    pub(super) counts: Counts,
}

pub(crate) struct Report {
    pub(super) scanned: usize,
    pub(super) files: Vec<FileCount>,
    pub(super) totals: Counts,
}

pub(super) fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(options) = parse(args)? else {
        return Ok(FeatureResult::ok(help()));
    };

    let report = if options.all {
        let root = util::project_root(cwd)?;
        collect_dir(&root, &options.languages)
    } else {
        let Some(path) = options.path.as_deref() else {
            return Err(format!("missing path or --all\n\n{}", help()));
        };
        let target = util::resolve(cwd, path);
        if target.is_file() {
            collect_file(&target, &options.languages)?
        } else if target.is_dir() {
            collect_dir(&target, &options.languages)
        } else {
            return Err(format!(
                "'{}' is not a file or directory\n\n{}",
                target.display(),
                help()
            ));
        }
    };

    let output = if options.json {
        to_json(&value(&report, options.limit))?
    } else {
        text(&report, options.limit, options.total)
    };
    Ok(FeatureResult::ok(output))
}

pub(crate) fn summary(cwd: Option<&str>) -> Counts {
    let root = match cwd.filter(|value| !value.is_empty()) {
        Some(value) => PathBuf::from(value),
        None => match std::env::current_dir() {
            Ok(dir) => dir,
            Err(_) => return Counts::default(),
        },
    };
    if !root.is_dir() {
        return Counts::default();
    }
    collect_dir(&root, &[]).totals
}

fn collect_file(path: &Path, languages: &[Language]) -> Result<Report, String> {
    if !language_allowed(path, languages) {
        return Err(format!(
            "'{}' does not match --language\n\n{}",
            path.display(),
            help()
        ));
    }
    let mut budget = MAX_TOTAL_LINE_BYTES;
    let Some(counts) = count_file(path, &mut budget) else {
        return Err(format!(
            "cannot count '{}': not a readable UTF-8 text file or exceeds the 1 MiB limit\n\n{}",
            path.display(),
            help()
        ));
    };
    Ok(Report {
        scanned: 1,
        files: vec![FileCount {
            path: util::file_name(path),
            counts,
        }],
        totals: counts,
    })
}

fn collect_dir(root: &Path, languages: &[Language]) -> Report {
    let files = walk(root, MAX_WALK_FILES, MAX_WALK_DEPTH);
    let scanned = files.len();
    let mut file_counts = Vec::new();
    let mut totals = Counts::default();
    let mut budget = MAX_TOTAL_LINE_BYTES;
    for file in files {
        if !language_allowed(&file, languages) {
            continue;
        }
        let Some(counts) = count_file(&file, &mut budget) else {
            continue;
        };
        totals.add(counts);
        file_counts.push(FileCount {
            path: relative_path(root, &file),
            counts,
        });
    }
    file_counts.sort_by(|left, right| left.path.cmp(&right.path));
    Report {
        scanned,
        files: file_counts,
        totals,
    }
}

fn language_allowed(path: &Path, languages: &[Language]) -> bool {
    languages.is_empty()
        || language_for(path).is_some_and(|language| languages.contains(&language))
}

fn count_file(path: &Path, budget: &mut u64) -> Option<Counts> {
    let metadata = std::fs::metadata(path).ok()?;
    if !metadata.is_file() {
        return None;
    }
    let size = metadata.len();
    if size > MAX_LINE_FILE_BYTES || size > *budget {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    *budget = budget.saturating_sub(bytes.len() as u64);
    if bytes[..bytes.len().min(4096)].contains(&0) {
        return None;
    }
    let text = std::str::from_utf8(&bytes).ok()?;
    let syntax = language_for(path)
        .map(syntax_for)
        .unwrap_or(CommentSyntax::NONE);
    Some(reviewers::count(text, syntax))
}

fn parse(args: &[String]) -> Result<Option<Options>, String> {
    if args.iter().any(|arg| util::is_help(arg)) {
        return Ok(None);
    }
    let mut options = Options {
        json: false,
        all: false,
        total: false,
        languages: Vec::new(),
        limit: DEFAULT_LIMIT,
        path: None,
    };
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "--json" => options.json = true,
            "--all" => options.all = true,
            "--total" => options.total = true,
            "--language" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("--language needs a value\n\n{}", help()))?;
                options.languages.extend(parse_languages(value)?);
            }
            value if value.starts_with("--language=") => {
                options
                    .languages
                    .extend(parse_languages(&value["--language=".len()..])?);
            }
            "--limit" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("--limit needs a value\n\n{}", help()))?;
                options.limit = parse_limit(value)?;
            }
            value if value.starts_with("--limit=") => {
                options.limit = parse_limit(&value["--limit=".len()..])?;
            }
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{}", help()));
            }
            value => {
                if options.path.is_some() {
                    return Err(format!("unexpected argument '{value}'\n\n{}", help()));
                }
                options.path = Some(value.to_string());
            }
        }
        index += 1;
    }
    if options.all && options.path.is_some() {
        return Err(format!("--all cannot be combined with a path\n\n{}", help()));
    }
    Ok(Some(options))
}

fn parse_languages(value: &str) -> Result<Vec<Language>, String> {
    let mut languages = Vec::new();
    for name in value.split(',').map(str::trim).filter(|name| !name.is_empty()) {
        let language = Language::from_key(name)
            .ok_or_else(|| format!("unknown language '{name}'\n\n{}", help()))?;
        if !languages.contains(&language) {
            languages.push(language);
        }
    }
    if languages.is_empty() {
        return Err(format!("--language needs at least one language\n\n{}", help()));
    }
    Ok(languages)
}

fn parse_limit(value: &str) -> Result<usize, String> {
    let limit: usize = value
        .parse()
        .map_err(|_| format!("invalid --limit '{value}'\n\n{}", help()))?;
    Ok(limit.min(MAX_LIMIT))
}

#[cfg(test)]
mod tests;
