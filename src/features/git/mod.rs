pub(crate) mod context;
mod history;
mod hygiene;
mod state;
mod workflow;

use xfetch_layer_api::LayerCommand;

use super::FeatureResult;
use super::feature::Feature;

const USAGE: &str = "xfetch dev git [status|branch|tags|since|stash|changelog|commit|hooks|tracked-ignored|large|binary]";

pub(crate) struct GitFeature;

pub(crate) static FEATURE: GitFeature = GitFeature;

impl Feature for GitFeature {
    fn name(&self) -> &'static str {
        "git"
    }

    fn summary(&self) -> &'static str {
        "Repository state, history and hygiene"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "dev git".to_string(),
            description: "Repository state, history and hygiene".to_string(),
            usage: USAGE.to_string(),
        }
    }
}

fn execute(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(first) = args.first() else {
        return state::status(&[], cwd);
    };
    if matches!(first.as_str(), "-h" | "--help" | "help") {
        return Ok(FeatureResult::ok(help()));
    }
    if first.starts_with('-') {
        return state::status(args, cwd);
    }
    let rest = &args[1..];
    match first.as_str() {
        "status" => state::status(rest, cwd),
        "branch" => state::branch(rest, cwd),
        "tags" => state::tags(rest, cwd),
        "since" => history::since(rest, cwd),
        "stash" => history::stash(rest, cwd),
        "changelog" => history::changelog(rest, cwd),
        "commit" => workflow::commit(rest),
        "hooks" => workflow::hooks(rest, cwd),
        "tracked-ignored" => hygiene::tracked_ignored(rest, cwd),
        "large" => hygiene::large(rest, cwd),
        "binary" => hygiene::binary(rest, cwd),
        other => Err(format!("unknown git command '{other}'\n\n{}", help())),
    }
}

fn help() -> String {
    format!(
        "Usage: {USAGE}\n\nRepository state, history and hygiene.\n\nCommands:\n  status           Repository, branch, commit, status and upstream\n  branch           Local branches with upstream, ahead/behind and markers\n  tags             Tags, latest tag and commits since it\n  since [ref]      Commits, files and authors since a reference\n  stash            Stash entries\n  changelog        Draft a changelog from conventional commits\n  commit <msg>     Validate a commit message\n  hooks            Git hooks and their state\n  tracked-ignored  Tracked files that match .gitignore\n  large            Largest tracked files\n  binary           Tracked binary files\n\nRun 'xfetch dev git <command> --help' for command options.\n"
    )
}
