use reviewers::hygiene::DEFAULT_MAX_LINE_LENGTH;

use super::help::help;
use crate::features::util;

pub(super) struct Options {
    pub(super) json: bool,
    pub(super) max_line: usize,
    pub(super) limit: Option<usize>,
    pub(super) path: Option<String>,
}

pub(super) fn parse(args: &[String]) -> Result<Option<Options>, String> {
    if args.iter().any(|arg| util::is_help(arg)) {
        return Ok(None);
    }
    let mut options = Options {
        json: false,
        max_line: DEFAULT_MAX_LINE_LENGTH,
        limit: None,
        path: None,
    };
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "--json" => options.json = true,
            "--max-line" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("--max-line needs a value\n\n{}", help()))?;
                options.max_line = parse_max_line(value)?;
            }
            value if value.starts_with("--max-line=") => {
                options.max_line = parse_max_line(&value["--max-line=".len()..])?;
            }
            "--limit" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("--limit needs a value\n\n{}", help()))?;
                options.limit = Some(parse_limit(value)?);
            }
            value if value.starts_with("--limit=") => {
                options.limit = Some(parse_limit(&value["--limit=".len()..])?);
            }
            "-h" | "--help" => return Ok(None),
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

pub(super) fn parse_max_line(value: &str) -> Result<usize, String> {
    let max_line: usize = value
        .parse()
        .map_err(|_| format!("invalid --max-line '{value}'\n\n{}", help()))?;
    if max_line == 0 {
        return Err(format!(
            "invalid --max-line '0' (must be positive)\n\n{}",
            help()
        ));
    }
    Ok(max_line)
}

fn parse_limit(value: &str) -> Result<usize, String> {
    value
        .parse()
        .map_err(|_| format!("invalid --limit '{value}'\n\n{}", help()))
}
