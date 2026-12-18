pub(super) fn help() -> String {
    "Usage: xfetch dev release notes [version] [--path <file>] [--json]\n\nExtract the changelog section for one version.\n\nArguments:\n  [version]        Version to extract (default: project version)\n\nOptions:\n  --path <file>    Changelog path (default: CHANGELOG.md)\n  --json           Print a JSON object\n  -h, --help\n".to_string()
}
