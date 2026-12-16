mod files;
mod targets;

use std::path::Path;

use serde_json::json;

use crate::features::{FeatureResult, to_json, util};

use reviewers::formats::md::heading_slugs;

use files::collect_files;
use targets::{extract_targets, is_external, split_anchor, strip_fences};

const MAX_LINKS: usize = 5_000;

pub(crate) fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut path = None;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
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
    let files = collect_files(&resolved)?;
    if files.is_empty() {
        return Err(format!("no Markdown files found under '{}'", resolved.display()));
    }

    let mut total_links = 0usize;
    let mut broken = Vec::new();
    for file in &files {
        let Ok(text) = util::read_text(file, util::MAX_FILE_BYTES) else {
            continue;
        };
        let headings = heading_slugs(&text);
        for (line_number, line) in strip_fences(&text).enumerate() {
            for target in extract_targets(&line) {
                total_links += 1;
                if total_links > MAX_LINKS {
                    break;
                }
                if is_external(&target) {
                    continue;
                }
                let (path_part, anchor) = split_anchor(&target);
                if path_part.is_empty() {
                    if let Some(anchor) = anchor
                        && !headings.contains(&anchor)
                    {
                        broken.push(json!({
                            "file": file.display().to_string(),
                            "line": line_number + 1,
                            "link": target,
                            "reason": "missing anchor",
                        }));
                    }
                    continue;
                }
                let base = file.parent().unwrap_or(Path::new("."));
                let target_path = base.join(&path_part);
                if !target_path.exists() {
                    broken.push(json!({
                        "file": file.display().to_string(),
                        "line": line_number + 1,
                        "link": target,
                        "reason": "missing file",
                    }));
                }
            }
        }
    }

    let value = json!({
        "files": files.len(),
        "links": total_links,
        "broken": broken,
    });
    let output = if json_output {
        to_json(&value)?
    } else if broken.is_empty() {
        format!("ok: {} link(s) in {} file(s)", total_links, files.len())
    } else {
        let mut text = format!(
            "{} broken link(s) of {} in {} file(s)\n",
            broken.len(),
            total_links,
            files.len()
        );
        for entry in &broken {
            text.push_str(&format!(
                "{}:{} {} ({})\n",
                entry["file"].as_str().unwrap_or(""),
                entry["line"].as_u64().unwrap_or(0),
                entry["link"].as_str().unwrap_or(""),
                entry["reason"].as_str().unwrap_or("")
            ));
        }
        text.truncate(text.trim_end().len());
        text
    };
    if broken.is_empty() {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::invalid(output))
    }
}

fn help() -> String {
    "Usage: xfetch dev review links <path> [--json]\n\nCheck relative Markdown links and heading anchors.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
