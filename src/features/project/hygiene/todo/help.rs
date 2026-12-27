pub(super) fn help() -> String {
    "Usage: xfetch dev project todo [--limit N] [--json]\n\nScan TODO/FIXME/HACK/XXX markers.\n\nOptions:\n  --limit <N>  Maximum markers listed (default: all; --limit=<N> also accepted)\n  --json       Print a JSON object\n  -h, --help\n".to_string()
}
