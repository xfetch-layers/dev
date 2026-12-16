// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

pub(crate) fn line_number(text: &str, offset: usize) -> usize {
    let end = offset.min(text.len());
    text.as_bytes()[..end]
        .iter()
        .filter(|byte| **byte == b'\n')
        .count()
        + 1
}

pub(crate) fn strip_bom(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

use super::json::Value;

pub(crate) fn parse_structured(text: &str) -> Result<Value, String> {
    match super::json::parse_value(text, false) {
        Ok(value) => Ok(value),
        Err(json_err) => match super::yaml::parse(text) {
            Ok(value) => Ok(value),
            Err(yaml_err) => Err(format!("JSON: {json_err}; {yaml_err}")),
        },
    }
}

pub(crate) fn resolve_pointer(root: &Value, pointer: &str) -> bool {
    if pointer.is_empty() {
        return true;
    }
    let Some(rest) = pointer.strip_prefix('/') else {
        return false;
    };
    let mut current = root;
    for raw in rest.split('/') {
        let token = raw.replace("~1", "/").replace("~0", "~");
        match current {
            Value::Object(entries) => match entries.iter().find(|(key, _)| key == &token) {
                Some((_, value)) => current = value,
                None => return false,
            },
            Value::Array(items) => match token.parse::<usize>() {
                Ok(index) if index < items.len() => current = &items[index],
                _ => return false,
            },
            _ => return false,
        }
    }
    true
}

pub(crate) fn validate_refs(root: &Value, label: &str, errors: &mut Vec<String>) {
    walk_refs(root, root, label, errors);
}

fn walk_refs(value: &Value, root: &Value, label: &str, errors: &mut Vec<String>) {
    match value {
        Value::Object(entries) => {
            for (key, child) in entries {
                if key == "$ref" {
                    match child {
                        Value::String(target) if target.trim().is_empty() => {
                            errors.push(format!("{label}: empty $ref"));
                        }
                        Value::String(target) if target.starts_with('#') => {
                            let pointer = target.strip_prefix('#').unwrap_or(target);
                            if !resolve_pointer(root, pointer) {
                                errors.push(format!("{label}: unresolved reference '{target}'"));
                            }
                        }
                        Value::String(_) => {}
                        _ => errors.push(format!("{label}: $ref must be a string")),
                    }
                }
                walk_refs(child, root, label, errors);
            }
        }
        Value::Array(items) => {
            for item in items {
                walk_refs(item, root, label, errors);
            }
        }
        _ => {}
    }
}
