pub(super) const USAGE: &str = "xfetch dev tree [path] [--limit N] [--hidden] [--dirs-only] [--size] [--metadata] [--stats] [--glyphs|--no-glyphs|--ascii] [--json]";

pub(super) fn help() -> String {
    format!(
        "Usage: {USAGE}\n\nDisplay a directory tree for the current project or the given path.\n\nArguments:\n  [path]           Directory to display (default: project root)\n\nOptions:\n  --limit <N>      Maximum entries to display (default: 500, max: 1000)\n  -a, --hidden     Include hidden files and directories\n  -d, --dirs-only  Show directories only\n  --size           Show file sizes and recursive directory sizes\n  --metadata       Show portable metadata for the root and entries\n  --stats          Show file, directory, symlink and byte totals\n  --glyphs         Use Unicode box-drawing connectors (default)\n  --no-glyphs      Use ASCII connectors\n  --ascii          Alias for --no-glyphs\n  --json           Print a JSON object\n  -h, --help\n\n--limit=<N> is also accepted.\n"
    )
}
