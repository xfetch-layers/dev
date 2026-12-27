pub(super) fn help() -> String {
    "Usage: xfetch dev project workspace [--json]\n\nList workspace members and duplicate dependency versions across Cargo, Node (npm/pnpm/yarn), Go and Python (uv/Poetry) workspaces.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
