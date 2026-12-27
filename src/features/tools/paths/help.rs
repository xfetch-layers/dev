pub(super) fn help() -> String {
    "Usage: xfetch dev tools path [name...] [--json]\n       xfetch dev tools paths [name...] [--json]\n\nLocate tools on PATH and report duplicate installations. Without names, checks every tool known to `tools versions`.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
