mod help;
use help::help;
use std::path::{Path, PathBuf};

use serde_json::json;

use crate::features::FeatureResult;
use crate::features::util;

const MAX_FILES: usize = 200;

pub(crate) fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    if args.iter().any(|arg| crate::features::util::is_help(arg)) {
        return Ok(FeatureResult::ok(help()));
    }
    let mut json_output = false;
    let mut shellcheck = false;
    let mut shell = "bash".to_string();
    let mut paths = Vec::new();
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json_output = true,
            "--shellcheck" => shellcheck = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(help())),
            "--shell" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err(format!("--shell needs a value\n\n{}", help()));
                };
                shell = value.clone();
            }
            value if value.starts_with("--shell=") => {
                shell = value["--shell=".len()..].to_string();
            }
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{}", help()));
            }
            value => paths.push(value.to_string()),
        }
        index += 1;
    }
    if paths.is_empty() {
        return Err(format!("missing path\n\n{}", help()));
    }
    if !matches!(shell.as_str(), "bash" | "sh" | "zsh") {
        return Err(format!("unsupported shell '{shell}' (use bash, sh or zsh)"));
    }
    if !util::command_exists(&shell) {
        return Err(format!("'{shell}' was not found on PATH"));
    }
    if shellcheck && !util::command_exists("shellcheck") {
        return Err("'shellcheck' was not found on PATH".to_string());
    }

    let mut files = Vec::new();
    for path in &paths {
        let resolved = util::resolve(cwd, path);
        collect(&resolved, &mut files);
    }
    if files.is_empty() {
        return Err("no shell scripts found".to_string());
    }

    let mut results = Vec::new();
    let mut invalid = 0;
    for file in files.iter().take(MAX_FILES) {
        let captured = if shellcheck {
            util::run("shellcheck", &[&file.display().to_string()], None)?
        } else {
            util::run(&shell, &["-n", &file.display().to_string()], None)?
        };
        if !captured.success {
            invalid += 1;
        }
        results.push(json!({
            "path": file.display().to_string(),
            "valid": captured.success,
            "error": if captured.stderr.is_empty() { serde_json::Value::Null } else { serde_json::Value::String(captured.stderr) },
        }));
    }

    let value = json!({ "files": results.len(), "invalid": invalid, "results": results });
    let output = if json_output {
        crate::features::to_json(&value)?
    } else if invalid == 0 {
        format!("ok: {} script(s)", results.len())
    } else {
        let mut text = format!("invalid: {invalid} of {} script(s)\n", results.len());
        for entry in &results {
            if !entry["valid"].as_bool().unwrap_or(false) {
                text.push_str(&format!(
                    "{}\n{}\n",
                    entry["path"].as_str().unwrap_or(""),
                    entry["error"].as_str().unwrap_or("")
                ));
            }
        }
        text.truncate(text.trim_end().len());
        text
    };
    if invalid == 0 {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::invalid(output))
    }
}

fn collect(path: &Path, files: &mut Vec<PathBuf>) {
    if path.is_file() {
        if is_shell(path) {
            files.push(path.to_path_buf());
        }
        return;
    }
    if !path.is_dir() {
        return;
    }
    let Ok(entries) = std::fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        if files.len() >= MAX_FILES {
            return;
        }
        let child = entry.path();
        if child.is_dir() {
            let name = util::file_name(&child);
            if matches!(name.as_str(), ".git" | "target" | "node_modules" | "vendor") {
                continue;
            }
            collect(&child, files);
        } else if child.is_file() && is_shell(&child) {
            files.push(child);
        }
    }
}

fn is_shell(path: &Path) -> bool {
    if matches!(
        path.extension().and_then(|extension| extension.to_str()),
        Some("sh") | Some("bash") | Some("zsh")
    ) {
        return true;
    }
    let Ok(metadata) = std::fs::metadata(path) else {
        return false;
    };
    if metadata.len() > 64 * 1024 {
        return false;
    }
    std::fs::read(path)
        .ok()
        .and_then(|bytes| {
            let first_line = bytes.split(|byte| *byte == b'\n').next()?.to_vec();
            String::from_utf8(first_line).ok()
        })
        .map(|line| line.starts_with("#!") && line.contains("sh"))
        .unwrap_or(false)
}

