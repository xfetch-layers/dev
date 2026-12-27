pub(super) const USAGE: &str = "xfetch dev summary [--lines] [--json]";

pub(super) fn help() -> String {
    "Usage: xfetch dev summary [--lines] [--json]\n\nCombine project detection and key tool versions.\n\nOptions:\n  --lines   Include aggregate code, comment and blank line counts\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
