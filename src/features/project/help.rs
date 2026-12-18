pub(super) const USAGE: &str = "xfetch dev project [detect|doctor|readme|license|editorconfig|structure|gitignore|env|todo|scripts|languages|frameworks|size|container|workspace|deps|ci]";

pub(super) fn help() -> String {
    format!(
        "Usage: {USAGE}\n\nProject detection, health and hygiene.\n\nCommands:\n  detect         Markers, languages and package managers (default; alias: project)\n  doctor         Aggregate project health checks\n  readme         README structure check\n  license        License detection and manifest consistency\n  editorconfig   Validate .editorconfig\n  structure      Expected files for the detected project type\n  gitignore      Suggested .gitignore patterns\n  env            Compare keys across .env, .env.example and .env.sample\n  todo           Scan TODO/FIXME/HACK/XXX markers\n  scripts        List script files with type and path\n  languages      Count files, bytes and lines per language\n  frameworks     Detect frameworks and tooling from manifests\n  size           Largest files and directories\n  container      Docker/Compose/devcontainer/.dockerignore detection\n  workspace      Cargo workspace members and duplicate versions\n  deps           Lockfile summary\n  ci             Detected CI configuration\n\nRun 'xfetch dev project <command> --help' for command options.\n"
    )
}
