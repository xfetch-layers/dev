pub(super) fn help() -> String {
    "Usage: xfetch dev project ports [--json]\n\nList ports exposed by Dockerfiles (EXPOSE) and published by Compose files.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
