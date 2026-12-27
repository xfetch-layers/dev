mod display;
mod help;
mod json;
mod options;
mod scan;
mod summary;
mod text;
mod time;

use help::{USAGE, help};

use dirrs::scan as scan_tree;
use xfetch_layer_api::LayerCommand;

use crate::features::util::is_help;
use crate::features::{FeatureResult, to_json, util};

use super::feature::Feature;

pub(crate) struct TreeFeature;

pub(crate) static FEATURE: TreeFeature = TreeFeature;

impl Feature for TreeFeature {
    fn name(&self) -> &'static str {
        "tree"
    }

    fn summary(&self) -> &'static str {
        "Display a directory tree"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "dev tree".to_string(),
            description: self.summary().to_string(),
            usage: USAGE.to_string(),
        }
    }
}

fn execute(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    if args.iter().any(|arg| is_help(arg)) {
        return Ok(FeatureResult::ok(help()));
    }
    let Some(options) = options::parse(args)? else {
        return Ok(FeatureResult::ok(help()));
    };
    let root = match &options.path {
        Some(path) => util::resolve(cwd, path),
        None => util::project_root(cwd)?,
    };
    let scan_options = scan::scan_options(&options);
    let output = if options.jsonl {
        json::stream_jsonl(&root, &scan_options, &options)?
    } else if options.all && !options.json && !options.size {
        text::stream_text(&root, &scan_options, &options)?
    } else {
        let tree = scan_tree(&root, &scan_options).map_err(|error| format!("{error}\n\n{}", help()))?;
        if options.json {
            to_json(&json::value(&tree, &options))?
        } else {
            text::render(&tree, &options)
        }
    };
    Ok(FeatureResult::ok(output))
}

#[cfg(test)]
mod tests;
