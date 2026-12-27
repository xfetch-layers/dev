pub(super) const USAGE: &str = "xfetch dev tools [versions|list|env|path|paths|toolchain]";

pub(super) fn help() -> String {
    format!(
        "Usage: {USAGE}\n\nInstalled tool and toolchain versions.\n\nCommands:\n  versions    Installed tool versions (default; alias: list)\n  env         OS, shell, terminal, CI and PATH snapshot\n  path        Locate tools on PATH and report duplicate installations (alias: paths)\n  toolchain   Pinned versions vs installed tools\n\nRun 'xfetch dev tools <command> --help' for command options.\n"
    )
}
