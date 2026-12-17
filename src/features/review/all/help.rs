pub(super) const USAGE: &str = "xfetch dev review all <path> [--json] [--line]";

pub(super) fn help() -> String {
    format!(
        "Usage: {USAGE}\nUsage: xfetch dev review --all <path> [--json] [--line]\n\nValidate every supported document under a path and check its links.\nEvery text result starts with the document path; JSON groups document reports\nand link entries.\n\nOptions:\n  --json    Print a JSON object\n  --line    Show source context for document errors (adds diagnostics with --json)\n  -h, --help\n"
    )
}
