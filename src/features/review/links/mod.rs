mod help;
use help::help;
mod files;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde_json::json;

use crate::features::{FeatureResult, to_json, util};

use reviewers::detect_format;
use reviewers::formats::links::{anchors, extract, is_external, split_anchor, supports_anchors};

use files::collect_files;

const MAX_LINKS: usize = 5_000;

pub(crate) fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    if args.iter().any(|arg| crate::features::util::is_help(arg)) {
        return Ok(FeatureResult::ok(help()));
    }
    let mut json_output = false;
    let mut all = false;
    let mut path = None;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "--all" => all = true,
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
        return Err(format!(
            "no supported files found under '{}'",
            resolved.display()
        ));
    }

    let mut total_links = 0usize;
    let mut broken = Vec::new();
    let mut entries = Vec::new();
    let mut anchor_cache: HashMap<PathBuf, Option<HashSet<String>>> = HashMap::new();
    'files: for (file, format) in &files {
        let file_name = file.display().to_string();
        let Ok(text) = util::read_text(file, util::MAX_FILE_BYTES) else {
            continue;
        };
        let known_anchors = anchors(*format, &text);
        for link in extract(*format, &text) {
            if total_links >= MAX_LINKS {
                break 'files;
            }
            total_links += 1;
            let target = link.target;
            let status = if is_external(&target) {
                "external"
            } else {
                let (path_part, anchor) = split_anchor(&target);
                if path_part.is_empty() {
                    if let Some(anchor) = anchor
                        && !known_anchors.contains(&anchor)
                    {
                        broken.push(json!({
                            "file": &file_name,
                            "line": link.line,
                            "link": &target,
                            "reason": "missing anchor",
                        }));
                        "missing anchor"
                    } else {
                        "ok"
                    }
                } else {
                    let base = file.parent().unwrap_or(Path::new("."));
                    let target_path = base.join(&path_part);
                    if !target_path.exists() {
                        broken.push(json!({
                            "file": &file_name,
                            "line": link.line,
                            "link": &target,
                            "reason": "missing file",
                        }));
                        "missing file"
                    } else if let Some(anchor) = anchor
                        && target_path.is_file()
                        && let Some(known) = target_anchors(&target_path, &mut anchor_cache)
                        && !known.contains(&anchor)
                    {
                        broken.push(json!({
                            "file": &file_name,
                            "line": link.line,
                            "link": &target,
                            "reason": "missing anchor",
                        }));
                        "missing anchor"
                    } else {
                        "ok"
                    }
                }
            };
            if all {
                entries.push(json!({
                    "file": &file_name,
                    "line": link.line,
                    "link": &target,
                    "status": status,
                }));
            }
        }
    }

    let mut value = json!({
        "files": files.len(),
        "links": total_links,
        "broken": broken,
    });
    if all {
        value["valid"] = json!(broken.is_empty());
        value["entries"] = json!(entries);
    }
    let output = if json_output {
        to_json(&value)?
    } else if all {
        if entries.is_empty() {
            format!("ok: 0 link(s) in {} file(s)", files.len())
        } else {
            entries
                .iter()
                .map(|entry| {
                    format!(
                        "{}:{} {} ({})",
                        entry["file"].as_str().unwrap_or(""),
                        entry["line"].as_u64().unwrap_or(0),
                        entry["link"].as_str().unwrap_or(""),
                        entry["status"].as_str().unwrap_or("")
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        }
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

fn target_anchors<'a>(
    path: &Path,
    cache: &'a mut HashMap<PathBuf, Option<HashSet<String>>>,
) -> Option<&'a HashSet<String>> {
    cache
        .entry(path.to_path_buf())
        .or_insert_with(|| {
            let format = detect_format(path)?;
            if !supports_anchors(format) {
                return None;
            }
            let text = util::read_text(path, util::MAX_FILE_BYTES).ok()?;
            Some(anchors(format, &text))
        })
        .as_ref()
}

#[cfg(test)]
mod tests;
