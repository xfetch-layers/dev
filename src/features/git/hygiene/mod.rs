use std::cmp::Reverse;
use std::io::Read;
use std::path::PathBuf;

use serde_json::json;

use crate::features::FeatureResult;
use crate::features::util::resolve;

use super::context::Git;
use super::super::to_json;

const SNIFF_BYTES: usize = 8192;
const MAX_SCAN_FILES: usize = 5_000;

pub(crate) fn tracked_ignored(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(tracked_ignored_help())),
            other => {
                return Err(format!(
                    "unknown argument '{other}'\n\n{}",
                    tracked_ignored_help()
                ));
            }
        }
    }

    let git = Git { cwd };
    git.root()?;
    let raw = git
        .ok(&["ls-files", "-ci", "--exclude-standard"])
        .unwrap_or_default();
    let files: Vec<String> = raw
        .lines()
        .filter(|line| !line.is_empty())
        .take(500)
        .map(str::to_string)
        .collect();
    let value = json!({ "count": files.len(), "files": files });
    let output = if json_output {
        to_json(&value)?
    } else if files.is_empty() {
        "no tracked files match .gitignore".to_string()
    } else {
        let mut text = format!(
            "tracked but ignored: {}\n\n",
            files.len()
        );
        for file in &files {
            text.push_str(file);
            text.push('\n');
        }
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}

pub(crate) fn large(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut limit = 20usize;
    let mut threshold_kb = 512u64;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(large_help())),
            "--limit" => {
                index += 1;
                limit = args
                    .get(index)
                    .and_then(|value| value.parse().ok())
                    .ok_or_else(|| format!("--limit needs a number\n\n{}", large_help()))?;
            }
            value if value.starts_with("--limit=") => {
                limit = value["--limit=".len()..]
                    .parse()
                    .map_err(|_| format!("invalid --limit\n\n{}", large_help()))?;
            }
            "--threshold" => {
                index += 1;
                threshold_kb = args
                    .get(index)
                    .and_then(|value| value.parse().ok())
                    .ok_or_else(|| format!("--threshold needs KiB\n\n{}", large_help()))?;
            }
            value if value.starts_with("--threshold=") => {
                threshold_kb = value["--threshold=".len()..]
                    .parse()
                    .map_err(|_| format!("invalid --threshold\n\n{}", large_help()))?;
            }
            other => return Err(format!("unknown argument '{other}'\n\n{}", large_help())),
        }
        index += 1;
    }

    let git = Git { cwd };
    git.root()?;
    let files = git.tracked_files()?;
    let threshold = threshold_kb.saturating_mul(1024);
    let mut total_bytes = 0u64;
    let mut matches = Vec::new();
    for file in &files {
        let path = resolve(cwd, file);
        let Ok(metadata) = std::fs::metadata(&path) else {
            continue;
        };
        let size = metadata.len();
        total_bytes += size;
        if size >= threshold {
            matches.push((file.clone(), size));
        }
    }
    matches.sort_by_key(|(_, size)| Reverse(*size));
    matches.truncate(limit);

    let value = json!({
        "tracked_files": files.len(),
        "threshold_bytes": threshold,
        "total_bytes": total_bytes,
        "files": matches.iter().map(|(path, size)| json!({ "path": path, "size_bytes": size })).collect::<Vec<_>>(),
    });
    let output = if json_output {
        to_json(&value)?
    } else if matches.is_empty() {
        format!(
            "no tracked files at or above {} KiB ({} tracked, {} total)",
            threshold_kb,
            files.len(),
            human_bytes(total_bytes)
        )
    } else {
        let mut text = format!(
            "threshold: {} KiB  tracked: {}  total: {}\n\n",
            threshold_kb,
            files.len(),
            human_bytes(total_bytes)
        );
        for (path, size) in &matches {
            text.push_str(&format!("{:>10}  {path}\n", human_bytes(*size)));
        }
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}

pub(crate) fn binary(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut limit = 50usize;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(binary_help())),
            "--limit" => {
                index += 1;
                limit = args
                    .get(index)
                    .and_then(|value| value.parse().ok())
                    .ok_or_else(|| format!("--limit needs a number\n\n{}", binary_help()))?;
            }
            value if value.starts_with("--limit=") => {
                limit = value["--limit=".len()..]
                    .parse()
                    .map_err(|_| format!("invalid --limit\n\n{}", binary_help()))?;
            }
            other => return Err(format!("unknown argument '{other}'\n\n{}", binary_help())),
        }
        index += 1;
    }

    let git = Git { cwd };
    git.root()?;
    let files = git.tracked_files()?;
    let mut matches = Vec::new();
    for file in files.iter().take(MAX_SCAN_FILES) {
        let path: PathBuf = resolve(cwd, file);
        let size = std::fs::metadata(&path).map(|metadata| metadata.len()).unwrap_or(0);
        if is_binary(&path, file) {
            matches.push((file.clone(), size));
        }
        if matches.len() >= limit {
            break;
        }
    }

    let value = json!({
        "count": matches.len(),
        "scanned": files.len().min(MAX_SCAN_FILES),
        "files": matches.iter().map(|(path, size)| json!({ "path": path, "size_bytes": size })).collect::<Vec<_>>(),
    });
    let output = if json_output {
        to_json(&value)?
    } else if matches.is_empty() {
        "no tracked binary files found".to_string()
    } else {
        let mut text = format!("tracked binary files: {}\n\n", matches.len());
        for (path, size) in &matches {
            text.push_str(&format!("{:>10}  {path}\n", human_bytes(*size)));
        }
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}

fn is_binary(path: &PathBuf, name: &str) -> bool {
    if let Some(extension) = name.rsplit('.').next().map(str::to_ascii_lowercase)
        && matches!(
            extension.as_str(),
            "png"
                | "jpg"
                | "jpeg"
                | "gif"
                | "pdf"
                | "zip"
                | "gz"
                | "xz"
                | "zst"
                | "bz2"
                | "7z"
                | "exe"
                | "dll"
                | "so"
                | "dylib"
                | "wasm"
                | "class"
                | "jar"
                | "ico"
                | "woff"
                | "woff2"
                | "ttf"
                | "otf"
                | "mp3"
                | "mp4"
                | "mov"
                | "webm"
        )
    {
        return true;
    }
    let Ok(mut file) = std::fs::File::open(path) else {
        return false;
    };
    let mut buffer = [0u8; SNIFF_BYTES];
    let Ok(read) = file.read(&mut buffer) else {
        return false;
    };
    buffer[..read].contains(&0)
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

fn tracked_ignored_help() -> String {
    "Usage: xfetch dev git tracked-ignored [--json]\n\nList tracked files that match .gitignore.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

fn large_help() -> String {
    "Usage: xfetch dev git large [--limit N] [--threshold KiB] [--json]\n\nList the largest tracked files above a threshold.\n\nOptions:\n  --limit <N>       Number of files to show (default: 20)\n  --threshold <KiB> Minimum size in KiB (default: 512)\n  --json            Print a JSON object\n  -h, --help\n".to_string()
}

fn binary_help() -> String {
    "Usage: xfetch dev git binary [--limit N] [--json]\n\nDetect tracked binary files by extension and content sniffing.\n\nOptions:\n  --limit <N>  Number of files to show (default: 50)\n  --json       Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_bytes() {
        assert_eq!(human_bytes(512), "512 B");
        assert_eq!(human_bytes(1536), "1.5 KiB");
        assert_eq!(human_bytes(2 * 1024 * 1024), "2.0 MiB");
    }
}
