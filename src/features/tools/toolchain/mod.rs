use serde_json::json;

use crate::features::FeatureResult;
use crate::features::util;

use super::args::parse_json;

pub(crate) fn toolchain(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let (json_output, help) = parse_json(args, toolchain_help)?;
    if help {
        return Ok(FeatureResult::ok(toolchain_help()));
    }
    let root = util::project_root(cwd)?;
    let pins = util::pinned_toolchain(&root);
    let mut entries = Vec::new();
    let mut mismatches = 0;
    for pin in &pins {
        let installed = util::tool_version(&pin.tool);
        let matches = installed
            .as_deref()
            .map(|value| util::version_matches(value, &pin.expected))
            .unwrap_or(false);
        if !matches {
            mismatches += 1;
        }
        entries.push(json!({
            "tool": pin.tool,
            "expected": pin.expected,
            "source": pin.source,
            "installed": installed,
            "matches": matches,
        }));
    }
    let value = json!({ "pins": entries.len(), "mismatches": mismatches, "toolchain": entries });
    let output = if json_output {
        crate::features::to_json(&value)?
    } else if entries.is_empty() {
        "no pinned toolchain files found".to_string()
    } else {
        let mut text = format!("pinned tools: {}  mismatches: {mismatches}\n\n", entries.len());
        for entry in &entries {
            text.push_str(&format!(
                "{:<8} expected {:<14} installed {:<22} {:<10} ({})\n",
                entry["tool"].as_str().unwrap_or(""),
                entry["expected"].as_str().unwrap_or(""),
                entry["installed"].as_str().unwrap_or("not found"),
                if entry["matches"].as_bool().unwrap_or(false) { "ok" } else { "mismatch" },
                entry["source"].as_str().unwrap_or("")
            ));
        }
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}

fn toolchain_help() -> String {
    "Usage: xfetch dev tools toolchain [--json]\n\nCompare pinned toolchain versions with installed tools.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
