use super::help::USAGE;
use crate::features::util::is_help;

pub(super) struct Options {
    pub(super) json: bool,
    pub(super) line: bool,
    pub(super) all: bool,
    pub(super) format: Option<String>,
    pub(super) limit: Option<usize>,
    pub(super) path: Option<String>,
}

pub(super) fn parse(args: &[String]) -> Result<Option<Options>, String> {
    if args.iter().any(|arg| is_help(arg)) {
        return Ok(None);
    }
    let mut options = Options {
        json: false,
        line: false,
        all: false,
        format: None,
        limit: None,
        path: None,
    };
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => options.json = true,
            "--line" => options.line = true,
            "--all" => options.all = true,
            "-h" | "--help" => return Ok(None),
            "--format" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err(format!("--format needs a value\n\n{USAGE}"));
                };
                options.format = Some(value.clone());
            }
            value if value.starts_with("--format=") => {
                options.format = Some(value["--format=".len()..].to_string());
            }
            "--limit" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err(format!("--limit needs a value\n\n{USAGE}"));
                };
                options.limit = Some(parse_limit(value)?);
            }
            value if value.starts_with("--limit=") => {
                options.limit = Some(parse_limit(&value["--limit=".len()..])?);
            }
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{USAGE}"));
            }
            value => {
                if options.path.is_some() {
                    return Err(format!("only one path is accepted\n\n{USAGE}"));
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
        .map_err(|_| format!("invalid --limit '{value}'\n\n{USAGE}"))
}
