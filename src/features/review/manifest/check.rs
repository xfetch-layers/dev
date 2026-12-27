use std::path::Path;

use serde_json::{Value, json};

use super::cargo::check_cargo;
use super::package::check_package;
use crate::features::util;

pub(super) fn check_manifest(file: &Path) -> Value {
    let path = file.display().to_string();
    let text = match util::read_text(file, util::MAX_FILE_BYTES) {
        Ok(text) => text,
        Err(error) => {
            return json!({
                "path": path,
                "kind": kind(file),
                "valid": false,
                "version": null,
                "errors": [error],
            });
        }
    };
    let name = util::file_name(file);
    if name == "Cargo.toml" || name.ends_with(".toml") {
        return check_cargo(file, &path, &text);
    }
    if name == "package.json" || name.ends_with(".json") {
        return check_package(file, &path, &text);
    }
    json!({
        "path": path,
        "kind": "unknown",
        "valid": false,
        "version": null,
        "errors": ["unsupported manifest; expected Cargo.toml or package.json"],
    })
}

fn kind(file: &Path) -> &'static str {
    let name = util::file_name(file);
    if name == "Cargo.toml" || name.ends_with(".toml") {
        "cargo"
    } else if name == "package.json" || name.ends_with(".json") {
        "npm"
    } else {
        "unknown"
    }
}
