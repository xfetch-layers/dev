pub(super) fn parse_json(
    args: &[String],
    help: fn() -> String,
) -> Result<(bool, bool), String> {
    let mut json_output = false;
    let mut help_requested = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => help_requested = true,
            other => return Err(format!("unknown argument '{other}'\n\n{}", help())),
        }
    }
    Ok((json_output, help_requested))
}
