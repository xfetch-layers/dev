use super::help::help;
use crate::features::util;

pub(super) struct Options {
    pub(super) json: bool,
    pub(super) shellcheck: bool,
    pub(super) shell: String,
    pub(super) limit: Option<usize>,
    pub(super) paths: Vec<String>,
}

pub(super) fn parse(args: &[String]) -> Result<Option<Options>, String> {
    if args.iter().any(|arg| util::is_help(arg)) {
        return Ok(None);
    }
    let mut options = Options {
        json: false,
        shellcheck: false,
        shell: "bash".to_string(),
        limit: None,
        paths: Vec::new(),
    };
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => options.json = true,
            "--shellcheck" => options.shellcheck = true,
            "-h" | "--help" => return Ok(None),
            "--shell" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err(format!("--shell needs a value\n\n{}", help()));
                };
                options.shell = value.clone();
            }
            value if value.starts_with("--shell=") => {
                options.shell = value["--shell=".len()..].to_string();
            }
            "--limit" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err(format!("--limit needs a value\n\n{}", help()));
                };
                options.limit = Some(parse_limit(value)?);
            }
            value if value.starts_with("--limit=") => {
                options.limit = Some(parse_limit(&value["--limit=".len()..])?);
            }
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{}", help()));
            }
            value => options.paths.push(value.to_string()),
        }
        index += 1;
    }
    if options.paths.is_empty() {
        return Err(format!("missing path\n\n{}", help()));
    }
    Ok(Some(options))
}

fn parse_limit(value: &str) -> Result<usize, String> {
    value
        .parse()
        .map_err(|_| format!("invalid --limit '{value}'\n\n{}", help()))
}
