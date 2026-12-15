use crate::features::FeatureResult;
use crate::features::project::root as project_root;
use crate::features::to_json;
use crate::features::util;

use super::walk::{MAX_WALK_DEPTH, MAX_WALK_FILES, walk};

mod detect;
mod render;
mod types;

use detect::{Detected, detect};
use render::{text, value};
use types::ScriptType;

const DEFAULT_LIMIT: usize = 200;
const MAX_SCRIPTS: usize = 500;

struct Options {
    json: bool,
    glyphs: bool,
    limit: usize,
    types: Option<Vec<ScriptType>>,
    path: Option<String>,
}

pub(crate) fn scripts(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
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

    let mut items: Vec<Detected> = Vec::new();
    for file in &files {
        if items.len() >= MAX_SCRIPTS {
            break;
        }
        let Some(detected) = detect(&root, file) else {
            continue;
        };
        if let Some(types) = &options.types
            && !types.contains(&detected.kind)
        {
            continue;
        }
        items.push(detected);
    }
    items.sort_by(|left, right| left.path.cmp(&right.path));
    items.truncate(options.limit);

    let output = if options.json {
        to_json(&value(&items, scanned))?
    } else {
        text(&items, scanned, options.glyphs)
    };
    Ok(FeatureResult::ok(output))
}

fn parse(args: &[String]) -> Result<Option<Options>, String> {
    let mut options = Options {
        json: false,
        glyphs: true,
        limit: DEFAULT_LIMIT,
        types: None,
        path: None,
    };
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "--json" => options.json = true,
            "--glyphs" => options.glyphs = true,
            "--no-glyphs" => options.glyphs = false,
            "-h" | "--help" => return Ok(None),
            "--limit" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("--limit needs a value\n\n{}", help()))?;
                options.limit = parse_limit(value)?;
            }
            "--type" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("--type needs a value\n\n{}", help()))?;
                options.types = Some(parse_types(value)?);
            }
            value if value.starts_with("--limit=") => {
                options.limit = parse_limit(&value["--limit=".len()..])?;
            }
            value if value.starts_with("--type=") => {
                options.types = Some(parse_types(&value["--type=".len()..])?);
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
    Ok(limit.min(MAX_SCRIPTS))
}

fn parse_types(value: &str) -> Result<Vec<ScriptType>, String> {
    let mut types = Vec::new();
    for part in value.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let kind = ScriptType::from_key(part)
            .ok_or_else(|| format!("unknown script type '{part}'\n\n{}", help()))?;
        if !types.contains(&kind) {
            types.push(kind);
        }
    }
    if types.is_empty() {
        return Err(format!("--type needs at least one type\n\n{}", help()));
    }
    Ok(types)
}

fn help() -> String {
    "Usage: xfetch dev project scripts [path] [--json] [--type <list>] [--limit N] [--glyphs|--no-glyphs]\n\nList script files with their type and path.\n\nArguments:\n  [path]          Directory to scan (default: current directory)\n\nOptions:\n  --type <list>   Only include these types: sh, ps1, bat, vbs, python, ruby, node, php, perl, lua, nu, r, julia, tcl, awk, sed, applescript, script\n  --limit <N>     Maximum entries (default: 200)\n  --glyphs        Show a Nerd Font glyph per script type (default)\n  --no-glyphs     Hide glyphs\n  --json          Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_path_argument() {
        let options = parse(&["site".to_string(), "--no-glyphs".to_string()])
            .unwrap()
            .unwrap();
        assert_eq!(options.path.as_deref(), Some("site"));
        assert!(!options.glyphs);

        assert!(parse(&["a".to_string(), "b".to_string()]).is_err());
        assert!(parse(&["--unknown".to_string()]).is_err());
    }
}
