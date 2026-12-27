use crate::features::FeatureResult;
use crate::features::registry;

mod cases;
mod contracts;
mod dispatch;
mod help;
mod help_commands;
mod help_precedence;
mod post_render;

fn run(parts: &[&str]) -> Result<FeatureResult, String> {
    let (name, args) = parts.split_first().expect("command");
    let feature = registry::find(name).expect("feature");
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_string()).collect();
    feature.run(&args, None)
}

fn run_help(parts: &[&str]) -> FeatureResult {
    let result = run(parts).expect("help result");
    assert_eq!(result.exit_code, 0, "{parts:?}: {}", result.stdout);
    result
}
