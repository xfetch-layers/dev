use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde_json::json;

use crate::features::FeatureResult;
use crate::features::util;

const MAX_FILES: usize = 500;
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
        crate::features::to_json(&value)?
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

fn collect_files(path: &Path) -> Result<Vec<PathBuf>, String> {
    if path.is_file() {
        return Ok(vec![path.to_path_buf()]);
    }
    if !path.is_dir() {
        return Err(format!("'{}' does not exist", path.display()));
    }
    let mut files = Vec::new();
    walk(path, 0, &mut files);
    Ok(files)
}

fn walk(dir: &Path, depth: usize, files: &mut Vec<PathBuf>) {
    if depth > 12 || files.len() >= MAX_FILES {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if files.len() >= MAX_FILES {
            return;
        }
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            let name = util::file_name(&path);
            if matches!(name.as_str(), ".git" | "target" | "node_modules" | "vendor") {
                continue;
            }
            walk(&path, depth + 1, files);
        } else if file_type.is_file()
            && matches!(
                path.extension().and_then(|extension| extension.to_str()),
                Some("md") | Some("markdown")
            )
        {
            files.push(path);
        }
    }
}

fn is_external(target: &str) -> bool {
    let lower = target.to_ascii_lowercase();
    lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("mailto:")
        || lower.starts_with("tel:")
        || lower.starts_with("ftp:")
        || lower.starts_with("//")
        || lower.starts_with("data:")
}

fn split_anchor(target: &str) -> (String, Option<String>) {
    match target.split_once('#') {
        Some((path, anchor)) => {
            let anchor = anchor.split('?').next().unwrap_or(anchor).to_string();
            (path.split('?').next().unwrap_or(path).to_string(), Some(anchor))
        }
        None => (target.split('?').next().unwrap_or(target).to_string(), None),
    }
}

fn extract_targets(line: &str) -> Vec<String> {
    let mut targets = Vec::new();
    let trimmed = line.trim_start();
    if trimmed.starts_with('[')
        && let Some((_, target)) = trimmed.split_once("]: ")
    {
        let target = target.trim().trim_matches(|c| c == '<' || c == '>');
        if !target.is_empty() {
            targets.push(target.to_string());
        }
    }
    let mut rest = line;
    while let Some(index) = rest.find("](") {
        let after = &rest[index + 2..];
        let (target, consumed) = if let Some(stripped) = after.strip_prefix('<') {
            match stripped.find('>') {
                Some(end) => (stripped[..end].to_string(), end + 2),
                None => break,
            }
        } else {
            match after.find(')') {
                Some(end) => (after[..end].to_string(), end + 1),
                None => break,
            }
        };
        let target = target.trim();
        if !target.is_empty() {
            targets.push(target.to_string());
        }
        rest = &after[consumed.min(after.len())..];
    }
    targets
}

fn strip_fences(text: &str) -> impl Iterator<Item = String> + '_ {
    let mut in_fence = false;
    text.lines().map(move |line| {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            return String::new();
        }
        if in_fence {
            String::new()
        } else {
            line.to_string()
        }
    })
}

pub(crate) fn heading_slugs(text: &str) -> HashSet<String> {
    let mut slugs = HashSet::new();
    let mut seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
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
        if !trimmed.starts_with('#') {
            continue;
        }
        let hashes = trimmed.chars().take_while(|c| *c == '#').count();
        if hashes == 0 || hashes > 6 {
            continue;
        }
        let title = trimmed[hashes..].trim();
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
        slugs.insert(slug);
    }
    slugs
}

pub(crate) fn slugify(title: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = false;
    for character in title.chars() {
        if character.is_ascii_alphanumeric() {
            slug.push(character.to_ascii_lowercase());
            last_dash = false;
        } else if (character.is_whitespace() || character == '-' || character == '_')
            && !slug.is_empty()
            && !last_dash
        {
            slug.push('-');
            last_dash = true;
        }
    }
    slug.trim_matches('-').to_string()
}

fn help() -> String {
    "Usage: xfetch dev review links <path> [--json]\n\nCheck relative Markdown links and heading anchors.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_slugs() {
        assert_eq!(slugify("Hello, World!"), "hello-world");
        assert_eq!(slugify("  Multiple   spaces  "), "multiple-spaces");
    }

    #[test]
    fn extracts_inline_and_reference_targets() {
        assert_eq!(extract_targets("see [x](doc.md)"), vec!["doc.md"]);
        assert_eq!(extract_targets("[id]: other.md"), vec!["other.md"]);
        assert_eq!(extract_targets("[x](<my file.md>)"), vec!["my file.md"]);
    }

    #[test]
    fn collects_unique_heading_anchors() {
        let slugs = heading_slugs("# One\n## Two\n## Two\n```\n# Not\n```\n");
        assert!(slugs.contains("one"));
        assert!(slugs.contains("two"));
        assert!(slugs.contains("two-1"));
        assert!(!slugs.contains("not"));
    }
}
