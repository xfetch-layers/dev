mod help;
use help::help;
mod options;
mod render;
mod scan;

use serde_json::json;

use crate::features::FeatureResult;
use crate::features::util::project_root;
use crate::features::to_json;

use super::super::walk::walk;

use options::parse;

pub(crate) fn todo(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(options) = parse(args)? else {
        return Ok(FeatureResult::ok(help()));
    };
    let root = project_root(cwd)?;
    let files = walk(&root);
    let matches = scan::scan(&root, &files, options.limit);

    let value = json!({
        "scanned": files.len(),
        "matches": matches.len(),
        "items": matches,
    });
    let output = if options.json {
        to_json(&value)?
    } else {
        render::text(&matches, files.len())
    };
    Ok(FeatureResult::ok(output))
}

fn marker(line: &str) -> Option<&'static str> {
    for marker in ["TODO", "FIXME", "HACK", "XXX"] {
        if let Some(index) = line.find(marker) {
            let before_ok = index == 0
                || !line[..index]
                    .chars()
                    .last()
                    .map(|c| c.is_ascii_alphanumeric() || c == '_')
                    .unwrap_or(false);
            if before_ok {
                return Some(marker);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests;
