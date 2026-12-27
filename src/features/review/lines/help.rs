pub(super) const USAGE: &str = "xfetch dev review lines <path> [--language <list>] [--by-dir|--folders] [--summary] [--metric code|code-comments|blank|all] [--total] [--json] [--limit N]";

pub(super) fn help() -> String {
    format!(
        "Usage: {USAGE}\n       xfetch dev review lines --all [--language <list>] [--by-dir|--folders] [--summary] [--metric code|code-comments|blank|all] [--total] [--json] [--limit N]\n\nCount code, comment and blank lines per file or per directory.\n\nArguments:\n  <path>             File or directory to count (required unless --all)\n\nOptions:\n  --all              Count all files under the current directory (cannot be combined with a path)\n  --language <list>  Only count these languages (comma-separated keys; repeatable; --language=<list> also accepted)\n  --by-dir, --folders Aggregate counts by immediate directory instead of per file\n  --summary          Print only the aggregate totals (ignores list output)\n  --metric <name>    Text metric: code, code-comments (aliases code+comments, code_comments), blank or all (alias lines)\n  --total            Append aggregate totals to the text list (file or directory blocks)\n  --limit <N>        Maximum files/directories listed (default: all; --limit=<N> also accepted)\n  --json             Print a JSON object (always includes code/comments/blank/lines/code_comments)\n  -h, --help\n"
    )
}
