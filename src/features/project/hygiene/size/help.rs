pub(super) fn help() -> String {
    "Usage: xfetch dev project size [--limit N] [--json]\n\nShow the largest files and directories.\n\nOptions:\n  --limit <N>  Number of entries (default: 15; --limit=<N> also accepted)\n  --json       Print a JSON object\n  -h, --help\n".to_string()
}
