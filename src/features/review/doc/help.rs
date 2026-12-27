use reviewers::formats::DocFormat;

pub(super) const USAGE: &str = "xfetch dev review doc <path> [--all] [--format auto|<format>] [--limit N] [--json] [--line]";

pub(super) fn help() -> String {
    let formats = DocFormat::ALL
        .iter()
        .map(|format| format.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "Usage: {USAGE}\n\nValidate a document or every document of a directory.\n\nOptions:\n  --all            Validate every supported document under a directory, inferring each format; prefixes every result with the document path\n  --limit <N>      Maximum documents validated in directory mode (default: all; --limit=<N> also accepted)\n  --format <name>  auto or one of: {formats} (directory input requires --all or an explicit format; --format=<name> also accepted)\n  --json           Print a JSON object\n  --line           Show the source line of each error with previous and next lines (adds diagnostics with --json)\n  -h, --help\n"
    )
}
