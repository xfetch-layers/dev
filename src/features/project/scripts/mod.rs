mod help;
use help::help;
use crate::features::FeatureResult;
use crate::features::util::project_root;
use crate::features::to_json;
use crate::features::util;

use super::walk::walk;

mod classify;
mod detect;
mod options;
mod render;
mod types;

use detect::{Detected, detect};
use options::parse;
use render::{text, value};

pub(crate) fn scripts(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(options) = parse(args)? else {
        return Ok(FeatureResult::ok(help()));
    };

    let root = match &options.path {
        Some(path) => {
            let resolved = util::resolve(cwd, path);
            if !resolved.is_dir() {
                return Err(format!(
                    "'{}' is not a directory\n\n{}",
                    resolved.display(),
                    help()
                ));
            }
            resolved
        }
        None => project_root(cwd)?,
    };
    let files = walk(&root);
    let scanned = files.len();

    let mut items: Vec<Detected> = Vec::new();
    for file in &files {
        let Some(detected) = detect(&root, file) else {
            continue;
        };
        if let Some(types) = &options.types
            && !types.contains(&detected.kind)
        {
            continue;
        }
        items.push(detected);
    }
    items.sort_by(|left, right| left.path.cmp(&right.path));
    if let Some(limit) = options.limit {
        items.truncate(limit);
    }

    let output = if options.json {
        to_json(&value(&items, scanned))?
    } else {
        text(&items, scanned, options.glyphs)
    };
    Ok(FeatureResult::ok(output))
}

#[cfg(test)]
mod tests;
