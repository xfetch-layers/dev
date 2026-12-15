use serde_json::{Value, json};

use crate::features::to_json;
use crate::features::util;

use super::detect::Detected;

pub(super) fn render(
    commands: &[Detected],
    run: bool,
    json_output: bool,
    cwd: Option<&str>,
) -> Result<(String, u32), String> {
    let mut entries = Vec::new();
    let mut failed = 0;
    for command in commands {
        let available = util::command_exists(&command.program);
        let mut entry = json!({
            "label": &command.label,
            "program": &command.program,
            "args": &command.args,
            "available": available,
        });
        if run && available {
            let borrowed: Vec<&str> = command.args.iter().map(String::as_str).collect();
            let captured = util::run(&command.program, &borrowed, cwd)?;
            if !captured.success {
                failed += 1;
            }
            entry["ran"] = json!(true);
            entry["success"] = json!(captured.success);
            if !captured.stderr.is_empty() {
                entry["stderr"] = json!(captured.stderr);
            }
        }
        entries.push(entry);
    }

    let value = json!({ "commands": entries });
    let output = if json_output {
        to_json(&value)?
    } else {
        let mut text = String::new();
        for entry in &entries {
            let status = if entry["available"].as_bool().unwrap_or(false) {
                if !run {
                    "available"
                } else if entry["success"].as_bool().unwrap_or(false) {
                    "ok"
                } else {
                    "failed"
                }
            } else {
                "missing"
            };
            let args = entry["args"]
                .as_array()
                .map(|args| {
                    args.iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .unwrap_or_default();
            text.push_str(&format!(
                "[{status:<9}] {} {} {}\n",
                entry["program"].as_str().unwrap_or(""),
                args,
                entry["label"].as_str().unwrap_or("")
            ));
            if let Some(stderr) = entry["stderr"].as_str() {
                text.push_str(&format!("  {stderr}\n"));
            }
        }
        text.truncate(text.trim_end().len());
        text
    };

    Ok((output, failed))
}
