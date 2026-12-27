mod help;
use help::help;
mod detect;
mod manifest;

use serde_json::json;

use crate::features::FeatureResult;
use crate::features::util::project_root;
use crate::features::to_json;
use crate::features::util;

use super::files::find_license;

use detect::detect_license;
use manifest::{license_matches, manifest_license};

pub(crate) fn license(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(json_output) = crate::features::util::parse_json_args(args, help)? else {
        return Ok(FeatureResult::ok(help()));
    };
    let root = project_root(cwd)?;
    let path = find_license(&root);
    let detected = path
        .as_ref()
        .and_then(|path| util::read_text(path, 16 * 1024).ok())
        .and_then(|text| detect_license(&text));
    let manifest = manifest_license(&root);
    let consistent = match (&detected, &manifest) {
        (Some(detected), Some(manifest)) => license_matches(detected, manifest),
        _ => true,
    };
    let valid = !(manifest.is_some() && detected.is_some() && !consistent);

    let value = json!({
        "license_file": path.as_ref().map(|path| util::display_path(path)),
        "detected": detected,
        "manifest": manifest,
        "consistent": consistent,
        "valid": valid,
    });
    let output = if json_output {
        to_json(&value)?
    } else {
        let mut text = String::new();
        text.push_str(&format!(
            "license file: {}\n",
            value["license_file"].as_str().unwrap_or("none")
        ));
        text.push_str(&format!(
            "detected: {}\n",
            detected.as_deref().unwrap_or("unknown")
        ));
        text.push_str(&format!(
            "manifest: {}\n",
            manifest.as_deref().unwrap_or("none")
        ));
        text.push_str(&format!(
            "consistent: {}",
            if consistent { "yes" } else { "no" }
        ));
        text
    };
    if valid {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::invalid(output))
    }
}

#[cfg(test)]
mod tests;
