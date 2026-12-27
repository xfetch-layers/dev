pub(super) fn help() -> String {
    "Usage: xfetch dev review imports <path> [--all] [--limit N] [--json]\n\nCheck relative file imports in JavaScript, JSX, TypeScript, TSX, MJS, CJS,\nMTS and CTS files. Bare package specifiers and URLs are reported as external.\n\nOptions:\n  --all     Print every import with its status (ok, external or missing), not only broken imports\n  --limit <N> Maximum files checked (default: all; --limit=<N> also accepted)\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
