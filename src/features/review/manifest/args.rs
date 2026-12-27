use super::help::help;
use crate::features::util;

pub(super) struct Options {
    pub(super) json: bool,
    pub(super) path: Option<String>,
}

pub(super) fn parse(args: &[String]) -> Result<Option<Options>, String> {
    if args.iter().any(|arg| util::is_help(arg)) {
        return Ok(None);
    }
    let mut options = Options {
        json: false,
        path: None,
    };
    for arg in args {
        match arg.as_str() {
            "--json" => options.json = true,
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
    }
    Ok(Some(options))
}
