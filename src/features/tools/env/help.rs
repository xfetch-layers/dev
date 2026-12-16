pub(super) fn help() -> String {
    "Usage: xfetch dev tools env [--json]\n\nSnapshot OS, shell, terminal, CI, locale and PATH facts (secrets are not printed).\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
