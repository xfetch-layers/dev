mod help;
use help::help;
use std::cmp::Reverse;

use serde_json::json;

use crate::features::FeatureResult;
use crate::features::util::project_root;
use crate::features::to_json;

use super::super::format::human_bytes;
use super::super::walk::{relative_path, walk};

pub(crate) fn size(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    if args.iter().any(|arg| crate::features::util::is_help(arg)) {
        return Ok(FeatureResult::ok(help()));
    }
    let mut json_output = false;
    let mut limit = None::<usize>;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(help())),
            "--limit" => {
                index += 1;
                limit = Some(
                    args.get(index)
                        .and_then(|value| value.parse().ok())
                        .ok_or_else(|| format!("--limit needs a number\n\n{}", help()))?,
                );
            }
            value if value.starts_with("--limit=") => {
                limit = Some(
                    value["--limit=".len()..]
                        .parse()
                        .map_err(|_| format!("invalid --limit\n\n{}", help()))?,
                );
            }
            value => return Err(format!("unknown argument '{value}'\n\n{}", help())),
        }
        index += 1;
    }

    let root = project_root(cwd)?;
    let files = walk(&root);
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
    let mut dirs: Vec<(String, u64)> = dirs.into_iter().collect();
    dirs.sort_by_key(|(_, size)| Reverse(*size));
    if let Some(limit) = limit {
        entries.truncate(limit);
        dirs.truncate(limit);
    }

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

