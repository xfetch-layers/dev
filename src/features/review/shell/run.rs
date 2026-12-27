use serde_json::json;

use super::args::parse;
use super::collect::collect_all;
use super::help::help;
use super::output::finish;
use crate::features::{FeatureResult, util};

pub(crate) fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(options) = parse(args)? else {
        return Ok(FeatureResult::ok(help()));
    };
    if !matches!(options.shell.as_str(), "bash" | "sh" | "zsh") {
        return Err(format!(
            "unsupported shell '{}' (use bash, sh or zsh)",
            options.shell
        ));
    }
    if !util::command_exists(&options.shell) {
        return Err(format!("'{}' was not found on PATH", options.shell));
    }
    if options.shellcheck && !util::command_exists("shellcheck") {
        return Err("'shellcheck' was not found on PATH".to_string());
    }

    let mut files = collect_all(cwd, &options.paths);
    if files.is_empty() {
        return Err("no shell scripts found".to_string());
    }
    if let Some(limit) = options.limit {
        files.truncate(limit);
    }

    let mut results = Vec::new();
    let mut invalid = 0;
    for file in &files {
        let captured = if options.shellcheck {
            util::run("shellcheck", &[&file.display().to_string()], None)?
        } else {
            util::run(&options.shell, &["-n", &file.display().to_string()], None)?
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
    finish(results, invalid, options.json)
}
