use serde_json::json;

use super::check::Summary;
use crate::features::{FeatureResult, to_json};

pub(super) fn finish(
    summary: Summary,
    json_output: bool,
    all: bool,
) -> Result<FeatureResult, String> {
    let Summary {
        files,
        links,
        broken,
        entries,
    } = summary;
    let mut value = json!({
        "files": files,
        "links": links,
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
            format!("ok: 0 link(s) in {files} file(s)")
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
        format!("ok: {links} link(s) in {files} file(s)")
    } else {
        let mut text = format!(
            "{} broken link(s) of {links} in {files} file(s)\n",
            broken.len(),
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
