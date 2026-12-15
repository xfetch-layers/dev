use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use crate::features::FeatureResult;
use crate::features::project::root as project_root;
use crate::features::to_json;
use crate::features::util;

use super::args::parse_json_flag;
use super::files::find_license;

pub(crate) fn license(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(json_output) = parse_json_flag(args, license_help)? else {
        return Ok(FeatureResult::ok(license_help()));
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

fn detect_license(text: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    if lower.contains("gnu affero general public license") {
        Some("AGPL".to_string())
    } else if lower.contains("gnu lesser general public license") {
        Some("LGPL".to_string())
    } else if lower.contains("gnu general public license") {
        Some("GPL".to_string())
    } else if lower.contains("apache license") {
        Some("Apache-2.0".to_string())
    } else if lower.contains("mozilla public license") {
        Some("MPL-2.0".to_string())
    } else if lower.contains("mit license") || lower.contains("permission is hereby granted, free of charge") {
        Some("MIT".to_string())
    } else if lower.contains("bsd 3-clause") || lower.contains("redistribution and use in source and binary forms") {
        Some("BSD".to_string())
    } else if lower.contains("isc license") || lower.contains("permission to use, copy, modify, and/or distribute") {
        Some("ISC".to_string())
    } else if lower.contains("this is free and unencumbered software released into the public domain") {
        Some("Unlicense".to_string())
    } else {
        None
    }
}

fn manifest_license(root: &Path) -> Option<String> {
    if let Ok(text) = fs::read_to_string(root.join("Cargo.toml"))
        && let Some(value) = util::parse_toml(&text)
        && let Some(license) = value
            .get("package")
            .and_then(|package| package.get("license"))
            .and_then(toml::Value::as_str)
    {
        return Some(license.to_string());
    }
    if let Ok(text) = fs::read_to_string(root.join("package.json"))
        && let Ok(value) = serde_json::from_str::<Value>(&text)
        && let Some(license) = value.get("license").and_then(Value::as_str)
    {
        return Some(license.to_string());
    }
    None
}

fn license_matches(detected: &str, manifest: &str) -> bool {
    let detected = detected.to_ascii_lowercase();
    let manifest = manifest.to_ascii_lowercase();
    let token = manifest
        .split(|c: char| !c.is_ascii_alphanumeric())
        .find(|part| part.len() > 2);
    match token {
        Some(token) => detected.contains(token),
        None => false,
    }
}

fn license_help() -> String {
    "Usage: xfetch dev project license [--json]\n\nDetect the license file and compare it with manifest metadata.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_mit_license() {
        assert_eq!(detect_license("MIT License\n\nPermission is hereby granted, free of charge"), Some("MIT".to_string()));
    }
}
