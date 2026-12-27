pub(super) fn help() -> String {
    "Usage: xfetch dev review shell <path>... [--shell bash|sh|zsh] [--shellcheck] [--limit N] [--json]\n\nSyntax-check shell scripts with '<shell> -n'.\n\nOptions:\n  --shell <name>  Interpreter to use: bash (default), sh or zsh; --shell=<name> also accepted\n  --shellcheck    Run shellcheck instead of the interpreter syntax check\n  --limit <N>     Maximum scripts checked (default: all; --limit=<N> also accepted)\n  --json          Print a JSON object\n  -h, --help\n".to_string()
}
