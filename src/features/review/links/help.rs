pub(super) fn help() -> String {
    "Usage: xfetch dev review links <path> [--all] [--limit N] [--json]\n\nCheck relative file links and anchors in Markdown, HTML, CSS, SVG, XML,
reStructuredText, AsciiDoc, Org, TeX, Typst, BibTeX, Protocol Buffers,
JSON/YAML structured documents and iCalendar.\n\nOptions:\n  --all     Print every link with its status (ok, external, missing file or missing anchor), not only broken links\n  --limit <N> Maximum files checked (default: all; --limit=<N> also accepted)\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
