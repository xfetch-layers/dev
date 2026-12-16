pub(super) const USAGE: &str = "xfetch dev check [--list] [--run] [--json]";

pub(super) fn help() -> String {
    "Usage: xfetch dev check [--list] [--run] [--json]\n\nDetect project formatters, linters and tests. Report only unless --run is given.\n\nOptions:\n  --run     Execute the detected commands\n  --list    Only list commands (default)\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
