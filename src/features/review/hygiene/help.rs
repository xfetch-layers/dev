pub(super) fn help() -> String {
    "Usage: xfetch dev review hygiene <path> [--max-line N] [--json]\n       xfetch dev review file-hygiene <path> [--max-line N] [--json]\n\nCheck plain-text hygiene: UTF-8 BOM, CRLF line endings, trailing
spaces or tabs, missing final newline and lines longer than --max-line.\n\nOptions:\n  --max-line N    Maximum line length in characters (default 120)\n  --json          Print a JSON object\n  -h, --help\n".to_string()
}
