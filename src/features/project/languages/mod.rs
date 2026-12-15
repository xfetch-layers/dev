use crate::features::FeatureResult;
use crate::features::project::root as project_root;
use crate::features::to_json;
use crate::features::util;

use super::walk::{MAX_WALK_DEPTH, MAX_WALK_FILES, walk};

mod classify;
mod language;
mod render;
mod stats;

use language::Language;
use render::{text, value};
use stats::{Stat, collect};

const DEFAULT_LIMIT: usize = 20;
const MAX_LANGUAGES: usize = 64;

struct Options {
    json: bool,
    glyphs: bool,
    primary: bool,
    limit: usize,
    path: Option<String>,
}

pub(crate) fn languages(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(options) = parse(args)? else {
        return Ok(FeatureResult::ok(help()));
    };

    let root = match &options.path {
        Some(path) => {
            let resolved = util::resolve(cwd, path);
            if !resolved.is_dir() {
                return Err(format!(
                    "'{}' is not a directory\n\n{}",
                    resolved.display(),
                    help()
                ));
            }
            resolved
        }
        None => project_root(cwd)?,
    };
    let files = walk(&root, MAX_WALK_FILES, MAX_WALK_DEPTH);
    let scanned = files.len();
    let stats = collect(&files);

    let total_files: u64 = stats.values().map(|stat| stat.files).sum();
    let total_bytes: u64 = stats.values().map(|stat| stat.bytes).sum();
    let total_lines: u64 = stats.values().map(|stat| stat.lines).sum();

    let mut items: Vec<(Language, Stat)> = stats.into_iter().collect();
    items.sort_by(|(left_lang, left), (right_lang, right)| {
        right
            .bytes
            .cmp(&left.bytes)
            .then_with(|| right.files.cmp(&left.files))
            .then_with(|| left_lang.key().cmp(right_lang.key()))
    });
    items.truncate(if options.primary { 1 } else { options.limit });

    let output = if options.json {
        to_json(&value(&items, scanned, total_files, total_bytes, total_lines))?
    } else {
        text(
            &items,
            scanned,
            total_files,
            total_bytes,
            total_lines,
            options.glyphs,
        )
    };
    Ok(FeatureResult::ok(output))
}

fn parse(args: &[String]) -> Result<Option<Options>, String> {
    let mut options = Options {
        json: false,
        glyphs: true,
        primary: false,
        limit: DEFAULT_LIMIT,
        path: None,
    };
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "--json" => options.json = true,
            "--glyphs" => options.glyphs = true,
            "--no-glyphs" => options.glyphs = false,
            "--primary" => options.primary = true,
            "-h" | "--help" => return Ok(None),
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
    Ok(Some(options))
}

fn parse_limit(value: &str) -> Result<usize, String> {
    let limit: usize = value
        .parse()
        .map_err(|_| format!("invalid --limit '{value}'\n\n{}", help()))?;
    Ok(limit.min(MAX_LANGUAGES))
}

fn help() -> String {
    "Usage: xfetch dev project languages [path] [--primary] [--json] [--limit N] [--glyphs|--no-glyphs]\n\nCount files, bytes and lines per language.\n\nArguments:\n  [path]          Directory to scan (default: current directory)\n\nOptions:\n  --primary       Only show the predominant language\n  --limit <N>     Maximum languages (default: 20)\n  --glyphs        Show a Nerd Font glyph per language (default)\n  --no-glyphs     Hide glyphs\n  --json          Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_options() {
        let options = parse(&[
            "site".to_string(),
            "--no-glyphs".to_string(),
            "--primary".to_string(),
            "--limit".to_string(),
            "5".to_string(),
        ])
        .unwrap()
        .unwrap();
        assert_eq!(options.path.as_deref(), Some("site"));
        assert!(!options.glyphs);
        assert!(options.primary);
        assert_eq!(options.limit, 5);

        assert!(parse(&["a".to_string(), "b".to_string()]).is_err());
        assert!(parse(&["--unknown".to_string()]).is_err());
    }
}
