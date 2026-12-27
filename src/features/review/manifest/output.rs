use serde_json::{Value, json};

use crate::features::{FeatureResult, to_json};

pub(super) fn finish(
    entries: Vec<Value>,
    valid_all: bool,
    json_output: bool,
) -> Result<FeatureResult, String> {
    let value = json!({ "valid": valid_all, "manifests": entries });
    let output = if json_output {
        to_json(&value)?
    } else {
        let mut text = String::new();
        for entry in &entries {
            text.push_str(&format!(
                "[{}] {} {}\n",
                if entry["valid"].as_bool().unwrap_or(false) {
                    "ok"
                } else {
                    "bad"
                },
                entry["path"].as_str().unwrap_or(""),
                entry["version"].as_str().unwrap_or("")
            ));
            for error in entry["errors"].as_array().into_iter().flatten() {
                text.push_str(&format!("  - {}\n", error.as_str().unwrap_or("")));
            }
        }
        text.truncate(text.trim_end().len());
        text
    };
    if valid_all {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::invalid(output))
    }
}
