use serde_json::{Value, json};

use super::EnvFile;

pub(super) fn no_env_value() -> Value {
    json!({
        "template": Value::Null,
        "files": [],
        "missing": [],
        "extra": [],
        "in_sync": true,
        "note": "no env files",
    })
}

pub(super) fn value(
    template: &str,
    files: &[EnvFile],
    missing: &[(&str, &str)],
    extra: &[(&str, &str)],
    in_sync: bool,
) -> Value {
    json!({
        "template": template,
        "files": files
            .iter()
            .map(|file| json!({ "path": file.name, "keys": file.keys.len() }))
            .collect::<Vec<_>>(),
        "missing": missing
            .iter()
            .map(|(file, key)| json!({ "file": file, "key": key }))
            .collect::<Vec<_>>(),
        "extra": extra
            .iter()
            .map(|(file, key)| json!({ "file": file, "key": key }))
            .collect::<Vec<_>>(),
        "in_sync": in_sync,
    })
}

pub(super) fn text(
    template: &str,
    files: &[EnvFile],
    missing: &[(&str, &str)],
    extra: &[(&str, &str)],
    in_sync: bool,
) -> String {
    let mut text = format!("template: {template}\n");
    for file in files {
        text.push_str(&format!("{}: {} key(s)\n", file.name, file.keys.len()));
    }
    if in_sync {
        text.push_str("in sync");
    } else {
        if !missing.is_empty() {
            text.push_str("missing:\n");
            for (file, key) in missing {
                text.push_str(&format!("  {file}: {key}\n"));
            }
        }
        if !extra.is_empty() {
            text.push_str("extra:\n");
            for (file, key) in extra {
                text.push_str(&format!("  {file}: {key}\n"));
            }
        }
        text = text.trim_end().to_string();
    }
    text
}
