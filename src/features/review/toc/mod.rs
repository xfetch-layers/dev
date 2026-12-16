use std::collections::HashMap;

use serde_json::json;

use crate::features::FeatureResult;
use crate::features::util;

use reviewers::formats::md::slugify;

pub(crate) fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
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
            headings.iter().map(|(_, _, slug)| slug.as_str()).collect();
        let mut missing = Vec::new();
        for line in text.lines() {
            let mut rest = line;
            while let Some(index) = rest.find("](#") {
                let after = &rest[index + 3..];
                let Some(end) = after.find(')') else {
                    break;
                };
                let anchor = &after[..end];
                if !known.contains(anchor) {
                    missing.push(anchor.to_string());
                }
                rest = &after[end..];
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
        "headings": headings.iter().map(|(level, text, slug)| json!({ "level": level, "text": text, "slug": slug })).collect::<Vec<_>>(),
        "toc": toc,
    });
    let output = if json_output {
        crate::features::to_json(&value)?
    } else {
        toc
    };
    Ok(FeatureResult::ok(output))
}

fn headings(text: &str) -> Vec<(usize, String, String)> {
    let mut headings = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut in_fence = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        let trimmed = line.trim_start();
        let level = trimmed.chars().take_while(|c| *c == '#').count();
        if level == 0 || level > 6 {
            continue;
        }
        let title = trimmed[level..].trim();
        if title.is_empty() {
            continue;
        }
        let base = slugify(title);
        let count = seen.entry(base.clone()).or_insert(0);
        let slug = if *count == 0 {
            base.clone()
        } else {
            format!("{base}-{count}")
        };
        *count += 1;
        headings.push((level, title.to_string(), slug));
    }
    headings
}

fn render(headings: &[(usize, String, String)]) -> String {
    if headings.is_empty() {
        return "no headings".to_string();
    }
    let mut toc = String::new();
    for (level, title, slug) in headings {
        let indent = "  ".repeat(level.saturating_sub(1));
        toc.push_str(&format!("{indent}- [{title}](#{slug})\n"));
    }
    toc.trim_end().to_string()
}

fn help() -> String {
    "Usage: xfetch dev review toc <path> [--check] [--json]\n\nPrint a Markdown table of contents or check anchor links.\n\nOptions:\n  --check   Verify that '#anchor' links resolve to headings\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_toc_and_unique_slugs() {
        let headings = headings("# Title\n## One\n## One\n");
        assert_eq!(headings.len(), 3);
        assert_eq!(headings[1].2, "one");
        assert_eq!(headings[2].2, "one-1");
        assert!(render(&headings).contains("- [One](#one)"));
    }
}
