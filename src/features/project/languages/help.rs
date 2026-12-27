pub(super) fn help() -> String {
    "Usage: xfetch dev project languages [path] [--primary] [--json] [--limit N] [--glyphs|--no-glyphs]\n\nCount files, bytes and lines per language.\n\nArguments:\n  [path]          Directory to scan (default: project root)\n\nOptions:\n  --primary       Only show the predominant language (overrides --limit)\n  --limit <N>     Maximum languages listed (default: all; --limit=<N> also accepted)\n  --glyphs        Show a Nerd Font glyph per language (default)\n  --no-glyphs     Hide glyphs\n  --json          Print a JSON object\n  -h, --help\n".to_string()
}
