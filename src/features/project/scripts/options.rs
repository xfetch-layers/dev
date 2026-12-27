use crate::features::util;

use super::help::help;
use super::types::ScriptType;

pub(super) struct Options {
    pub(super) json: bool,
    pub(super) glyphs: bool,
    pub(super) limit: Option<usize>,
    pub(super) types: Option<Vec<ScriptType>>,
    pub(super) path: Option<String>,
}

pub(super) fn parse(args: &[String]) -> Result<Option<Options>, String> {
    if args.iter().any(|arg| util::is_help(arg)) {
        return Ok(None);
    }
    let mut options = Options {
        json: false,
        glyphs: true,
        limit: None,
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
                options.limit = Some(parse_limit(value)?);
            }
            "--type" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("--type needs a value\n\n{}", help()))?;
                options.types = Some(parse_types(value)?);
            }
            value if value.starts_with("--limit=") => {
                options.limit = Some(parse_limit(&value["--limit=".len()..])?);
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
    value
        .parse()
        .map_err(|_| format!("invalid --limit '{value}'\n\n{}", help()))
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
