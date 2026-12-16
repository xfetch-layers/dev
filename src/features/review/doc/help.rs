use reviewers::formats::DocFormat;

pub(super) const USAGE: &str = "xfetch dev review doc <path> [--format auto|<format>] [--json] [--line]";

pub(super) fn help() -> String {
    let formats = DocFormat::ALL
        .iter()
        .map(|format| format.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "Usage: {USAGE}\n\nValidate a document or every document of a directory.\n\nOptions:\n  --format <name>  auto or one of: {formats} (directory input requires an explicit format; --format=<name> also accepted)\n  --json           Print a JSON object\n  --line           Show the source line of each error with previous and next lines (adds diagnostics with --json)\n  -h, --help\n"
    )
}
