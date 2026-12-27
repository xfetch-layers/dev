use super::check::Summary;
use serde_json::json;
use crate::features::{FeatureResult, to_json};

pub(super) fn finish(
    summary: Summary,
    json_output: bool,
    all: bool,
) -> Result<FeatureResult, String> {
    let Summary {
        files,
        imports,
        broken,
        entries,
    } = summary;
    let mut value = json!({
        "files": files,
        "imports": imports,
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
            format!("ok: 0 import(s) in {files} file(s)")
        } else {
            entries
                .iter()
                .map(|entry| {
                    format!(
                        "{}:{} [{}] {} ({})",
                        entry["file"].as_str().unwrap_or(""),
                        entry["line"].as_u64().unwrap_or(0),
                        entry["kind"].as_str().unwrap_or(""),
                        entry["import"].as_str().unwrap_or(""),
                        entry["status"].as_str().unwrap_or("")
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        }
    } else if broken.is_empty() {
        format!("ok: {imports} import(s) in {files} file(s)")
    } else {
        let mut text = format!(
            "{} broken import(s) of {imports} in {files} file(s)\n",
            broken.len(),
        );
        for entry in &broken {
            text.push_str(&format!(
                "{}:{} [{}] {} ({})\n",
                entry["file"].as_str().unwrap_or(""),
                entry["line"].as_u64().unwrap_or(0),
                entry["kind"].as_str().unwrap_or(""),
                entry["import"].as_str().unwrap_or(""),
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
