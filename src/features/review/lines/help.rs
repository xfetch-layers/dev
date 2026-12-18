pub(super) const USAGE: &str = "xfetch dev review lines <path> [--language <list>] [--total] [--json] [--limit N]";

pub(super) fn help() -> String {
    format!(
        "Usage: {USAGE}\n       xfetch dev review lines --all [--json] [--limit N]\n\nCount code and comment lines per file.\n\nArguments:\n  <path>          File or directory to count\n  --all           Count all files under the current directory\n\nOptions:\n  --limit <N>     Maximum files listed (default: 200; --limit=<N> also accepted)\n  --json          Print a JSON object\n  -h, --help\n"
    )
}
