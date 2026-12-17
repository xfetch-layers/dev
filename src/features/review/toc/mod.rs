mod help;
use help::help;

use serde_json::json;

use crate::features::FeatureResult;
use crate::features::util;

use reviewers::DocFormat;
use reviewers::formats::links::{extract, split_anchor};
use reviewers::formats::md::{Heading, headings};

pub(crate) fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    if args.iter().any(|arg| crate::features::util::is_help(arg)) {
        return Ok(FeatureResult::ok(help()));
    }
    let mut json_output = false;
    let mut check = false;
    let mut path = None;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "--check" => check = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(help())),
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{}", help()));
            }
            value => {
                if path.is_some() {
                    return Err(format!("only one path is accepted\n\n{}", help()));
                }
                path = Some(value.to_string());
            }
        }
    }
    let path = path.ok_or_else(|| format!("missing path\n\n{}", help()))?;
    let resolved = util::resolve(cwd, &path);
    let text = util::read_text(&resolved, util::MAX_FILE_BYTES)?;
    let headings = headings(&text);
    let toc = render(&headings);

    if check {
        let known: std::collections::HashSet<&str> =
            headings.iter().map(|heading| heading.slug.as_str()).collect();
        let mut missing = Vec::new();
        for link in extract(DocFormat::Markdown, &text) {
            let (path, anchor) = split_anchor(&link.target);
            if path.is_empty()
                && let Some(anchor) = anchor
                && !known.contains(anchor.as_str())
            {
                missing.push(anchor);
            }
        }
        let value = json!({
            "path": resolved.display().to_string(),
            "headings": headings.len(),
            "missing_anchors": missing,
        });
        let output = if json_output {
            crate::features::to_json(&value)?
        } else if missing.is_empty() {
            format!("ok: {} heading(s), all anchors resolve", headings.len())
        } else {
            let mut text = format!("{} missing anchor(s)\n", missing.len());
            for anchor in &missing {
                text.push_str(&format!("- #{anchor}\n"));
            }
            text.truncate(text.trim_end().len());
            text
        };
        return if missing.is_empty() {
            Ok(FeatureResult::ok(output))
        } else {
            Ok(FeatureResult::invalid(output))
        };
    }

    let value = json!({
        "path": resolved.display().to_string(),
        "headings": headings.iter().map(|heading| json!({
            "level": heading.level,
            "text": heading.title,
            "slug": heading.slug,
        })).collect::<Vec<_>>(),
        "toc": toc,
    });
    let output = if json_output {
        crate::features::to_json(&value)?
    } else {
        toc
    };
    Ok(FeatureResult::ok(output))
}

fn render(headings: &[Heading]) -> String {
    if headings.is_empty() {
        return "no headings".to_string();
    }
    let mut toc = String::new();
    for heading in headings {
        let indent = "  ".repeat(heading.level.saturating_sub(1));
        toc.push_str(&format!(
            "{indent}- [{}](#{})\n",
            heading.title, heading.slug
        ));
    }
    toc.trim_end().to_string()
}

#[cfg(test)]
mod tests;
