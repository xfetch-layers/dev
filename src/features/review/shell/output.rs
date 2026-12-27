use serde_json::json;

use crate::features::{FeatureResult, to_json};

pub(super) fn finish(
    results: Vec<serde_json::Value>,
    invalid: usize,
    json_output: bool,
) -> Result<FeatureResult, String> {
    let value = json!({ "files": results.len(), "invalid": invalid, "results": results });
    let output = if json_output {
        to_json(&value)?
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
