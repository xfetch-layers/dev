pub(crate) fn is_help(arg: &str) -> bool {
    matches!(arg, "-h" | "--help" | "help")
}

pub(crate) fn parse_json_args(
    args: &[String],
    help: fn() -> String,
) -> Result<Option<bool>, String> {
    if args.iter().any(|arg| is_help(arg)) {
        return Ok(None);
    }
    let mut json_output = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            other => return Err(format!("unknown argument '{other}'\n\n{}", help())),
        }
    }
    Ok(Some(json_output))
}
