pub(super) fn help() -> String {
    "Usage: xfetch dev review toc <path> [--check] [--json]\n\nPrint a Markdown table of contents or check anchor links.\n\nOptions:\n  --check   Verify that '#anchor' links resolve to headings\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
