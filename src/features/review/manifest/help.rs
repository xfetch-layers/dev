pub(super) fn help() -> String {
    "Usage: xfetch dev review manifest [path] [--json]\n\nValidate Cargo.toml and package.json manifests and their versions.\n\nArguments:\n  [path]    Manifest file (default: Cargo.toml and package.json in the project root)\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
