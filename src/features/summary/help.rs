pub(super) const USAGE: &str = "xfetch dev summary [--json]";

pub(super) fn help() -> String {
    "Usage: xfetch dev summary [--json]\n\nCombine project detection and key tool versions.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
