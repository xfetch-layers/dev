mod compose;
mod docker;
mod help;
mod model;
mod render;
mod yaml;

use help::help;

use crate::features::{FeatureResult, to_json};
use crate::features::util;
use crate::features::util::project_root;

pub(crate) fn ports(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(json_output) = util::parse_json_args(args, help)? else {
        return Ok(FeatureResult::ok(help()));
    };
    let root = project_root(cwd)?;
    let mut entries = docker::collect(&root);
    entries.extend(compose::collect(&root));
    let output = if json_output {
        to_json(&render::value(&entries))?
    } else {
        render::text(&entries)
    };
    Ok(FeatureResult::ok(output))
}

#[cfg(test)]
mod tests;
