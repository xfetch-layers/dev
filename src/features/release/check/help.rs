pub(super) fn help() -> String {
    "Usage: xfetch dev release [check] [--json]\n\nVerify that Cargo.toml, xfetch-layer.json, index.json and CHANGELOG.md agree.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
