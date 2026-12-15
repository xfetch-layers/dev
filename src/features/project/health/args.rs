pub(super) fn parse_json_flag(
    args: &[String],
    help: fn() -> String,
) -> Result<Option<bool>, String> {
    let mut json_output = false;
    let mut help_requested = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => help_requested = true,
            other => return Err(format!("unknown argument '{other}'\n\n{}", help())),
        }
    }
    Ok((!help_requested).then_some(json_output))
}
