pub(super) fn help() -> String {
    "Usage: xfetch dev project env [--json]\n\nCompare variable keys across .env, .env.example and .env.sample in the
project root. Values are never printed.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
