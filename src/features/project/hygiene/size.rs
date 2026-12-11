use std::cmp::Reverse;

use serde_json::json;

use crate::features::FeatureResult;
use crate::features::project::root as project_root;
use crate::features::to_json;

use super::walk::{MAX_WALK_DEPTH, MAX_WALK_FILES, relative_path, walk};

pub(crate) fn size(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut limit = 15usize;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(size_help())),
            "--limit" => {
                index += 1;
                limit = args
                    .get(index)
                    .and_then(|value| value.parse().ok())
                    .ok_or_else(|| format!("--limit needs a number\n\n{}", size_help()))?;
            }
            value if value.starts_with("--limit=") => {
                limit = value["--limit=".len()..]
                    .parse()
                    .map_err(|_| format!("invalid --limit\n\n{}", size_help()))?;
            }
            value => return Err(format!("unknown argument '{value}'\n\n{}", size_help())),
        }
        index += 1;
    }

    let root = project_root(cwd)?;
    let files = walk(&root, MAX_WALK_FILES, MAX_WALK_DEPTH);
    let mut total = 0u64;
    let mut entries: Vec<(String, u64)> = Vec::new();
    let mut dirs: std::collections::BTreeMap<String, u64> = std::collections::BTreeMap::new();
    for file in &files {
        let Ok(metadata) = std::fs::metadata(file) else {
            continue;
        };
        let size = metadata.len();
        total += size;
        let relative = relative_path(&root, file);
        let top = relative.split('/').next().unwrap_or("").to_string();
        *dirs.entry(top).or_insert(0) += size;
        entries.push((relative, size));
    }
    entries.sort_by_key(|(_, size)| Reverse(*size));
    entries.truncate(limit);
    let mut dirs: Vec<(String, u64)> = dirs.into_iter().collect();
    dirs.sort_by_key(|(_, size)| Reverse(*size));
    dirs.truncate(limit);

    let value = json!({
        "files": files.len(),
        "total_bytes": total,
        "top_files": entries.iter().map(|(path, size)| json!({ "path": path, "size_bytes": size })).collect::<Vec<_>>(),
        "top_dirs": dirs.iter().map(|(path, size)| json!({ "path": path, "size_bytes": size })).collect::<Vec<_>>(),
    });
    let output = if json_output {
        to_json(&value)?
    } else {
        let mut text = format!(
            "files: {}  total: {}\n\nlargest files:\n",
            files.len(),
            human_bytes(total)
        );
        for (path, size) in &entries {
            text.push_str(&format!("{:>10}  {path}\n", human_bytes(*size)));
        }
        text.push_str("\nlargest directories:\n");
        for (path, size) in &dirs {
            text.push_str(&format!("{:>10}  {path}\n", human_bytes(*size)));
        }
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}

fn human_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} {}", bytes, UNITS[unit])
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

fn size_help() -> String {
    "Usage: xfetch dev project size [--limit N] [--json]\n\nShow the largest files and directories.\n\nOptions:\n  --limit <N>  Number of entries (default: 15)\n  --json       Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_bytes() {
        assert_eq!(human_bytes(2048), "2.0 KiB");
    }
}
