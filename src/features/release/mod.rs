mod args;
mod check;
mod semver;
mod versions;

use xfetch_layer_api::LayerCommand;

use crate::features::FeatureResult;

use super::feature::Feature;

const USAGE: &str = "xfetch dev release [check|semver]";

pub(crate) struct ReleaseFeature;

pub(crate) static FEATURE: ReleaseFeature = ReleaseFeature;

impl Feature for ReleaseFeature {
    fn name(&self) -> &'static str {
        "release"
    }

    fn summary(&self) -> &'static str {
        "Release preflight and version consistency"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "dev release".to_string(),
            description: "Release preflight and version consistency".to_string(),
            usage: USAGE.to_string(),
        }
    }
}

fn execute(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(first) = args.first() else {
        return check::check(&[], cwd);
    };
    if matches!(first.as_str(), "-h" | "--help" | "help") {
        return Ok(FeatureResult::ok(help()));
    }
    if first.starts_with('-') {
        return check::check(args, cwd);
    }
    let rest = &args[1..];
    match first.as_str() {
        "check" => check::check(rest, cwd),
        "semver" => semver::semver(rest, cwd),
        other => Err(format!("unknown release command '{other}'\n\n{}", help())),
    }
}

fn help() -> String {
    format!(
        "Usage: {USAGE}\n\nRelease preflight and version consistency.\n\nCommands:\n  check     Verify versions, changelog, git state and tag (default)\n  semver    Validate semver values\n\nRun 'xfetch dev release <command> --help' for command options.\n"
    )
}

#[cfg(test)]
mod tests {
    use crate::features::util;

    #[test]
    fn semver_accepts_and_rejects() {
        assert!(util::is_semver("0.2.0"));
        assert!(util::is_semver("v1.2.3-rc.1+build"));
        assert!(!util::is_semver("1.2"));
        assert!(!util::is_semver("main"));
    }
}
