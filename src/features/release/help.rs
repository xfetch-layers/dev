pub(super) const USAGE: &str = "xfetch dev release [check|semver|notes]";

pub(super) fn help() -> String {
    format!(
        "Usage: {USAGE}\n\nRelease preflight and version consistency.\n\nCommands:\n  check     Verify versions and changelog consistency (default)\n  semver    Validate semver values\n  notes     Extract changelog notes for one version\n\nRun 'xfetch dev release <command> --help' for command options.\n"
    )
}
