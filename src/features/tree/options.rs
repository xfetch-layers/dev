use super::help::help;
use crate::features::util;

pub(super) const DEFAULT_LIMIT: usize = 500;
pub(super) const MAX_ENTRIES: usize = 1000;

pub(super) struct Options {
    pub(super) json: bool,
    pub(super) glyphs: bool,
    pub(super) hidden: bool,
    pub(super) dirs_only: bool,
    pub(super) size: bool,
    pub(super) metadata: bool,
    pub(super) stats: bool,
    pub(super) limit: usize,
    pub(super) path: Option<String>,
}

pub(super) fn parse(args: &[String]) -> Result<Option<Options>, String> {
    if args.iter().any(|arg| util::is_help(arg)) {
        return Ok(None);
    }
    let mut options = Options {
        json: false,
        glyphs: true,
        hidden: false,
        dirs_only: false,
        size: false,
        metadata: false,
        stats: false,
        limit: DEFAULT_LIMIT,
        path: None,
    };
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "--json" => options.json = true,
            "--glyphs" => options.glyphs = true,
            "--no-glyphs" | "--ascii" => options.glyphs = false,
            "-a" | "--hidden" => options.hidden = true,
            "-d" | "--dirs-only" => options.dirs_only = true,
            "--size" => options.size = true,
            "--metadata" => options.metadata = true,
            "--stats" => options.stats = true,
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
                    return Err(format!("only one path is accepted\n\n{}", help()));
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
    Ok(limit.min(MAX_ENTRIES))
}

