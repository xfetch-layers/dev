mod help;
use help::help;
use crate::features::FeatureResult;
use crate::features::util::project_root;
use crate::features::to_json;
use crate::features::util;

use super::walk::walk;

mod catalog;
mod manifests;
mod matchers;
mod options;
mod render;
mod scan;

pub(crate) fn frameworks(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(options) = options::parse(args)? else {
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
    let report = scan::scan(&root, &files);
    let manifests = report.manifests;
    let mut items = report.items;

    if let Some(kinds) = &options.kinds {
        items.retain(|(definition, _)| kinds.contains(&definition.kind));
    }
    items.sort_by(|(left_definition, left_sources), (right_definition, right_sources)| {
        left_definition
            .kind
            .cmp(&right_definition.kind)
            .then_with(|| right_sources.len().cmp(&left_sources.len()))
            .then_with(|| left_definition.name.cmp(right_definition.name))
    });
    let limit = if options.primary { Some(1) } else { options.limit };
    if let Some(limit) = limit {
        items.truncate(limit);
    }

    let output = if options.json {
        to_json(&render::value(&items, scanned, manifests))?
    } else {
        render::text(&items, scanned, manifests, options.glyphs)
    };
    Ok(FeatureResult::ok(output))
}

#[cfg(test)]
mod tests;
