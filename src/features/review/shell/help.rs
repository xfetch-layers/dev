pub(super) fn help() -> String {
    "Usage: xfetch dev review shell <path>... [--shell bash|sh|zsh] [--shellcheck] [--json]\n\nSyntax-check shell scripts with '<shell> -n'.\n\nOptions:\n  --shell <name>  Interpreter to use (default: bash; --shell=<name> also accepted)\n  --shellcheck    Run shellcheck instead of the interpreter syntax check\n  --json          Print a JSON object\n  -h, --help\n".to_string()
}
