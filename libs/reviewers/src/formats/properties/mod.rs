// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashMap;

pub(super) fn validate(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let mut keys: HashMap<String, usize> = HashMap::new();
    let lines: Vec<&str> = text.lines().collect();
    let mut index = 0;
    while index < lines.len() {
        let start = index + 1;
        let mut logical = lines[index].to_string();
        while has_continuation(&logical) {
            logical.pop();
            index += 1;
            if index >= lines.len() {
                errors.push(format!("line {start}: line continuation at end of file"));
                break;
            }
            logical.push_str(lines[index].trim_start());
        }
        let trimmed = logical.trim();
        if !trimmed.is_empty() && !trimmed.starts_with('#') && !trimmed.starts_with('!') {
            let body = trimmed.trim_start_matches([' ', '\t']);
            if body.starts_with('=') || body.starts_with(':') {
                errors.push(format!("line {start}: property key is empty"));
            } else if let Some(separator) = first_separator(body) {
                let key = body[..separator].trim_end();
                if !key.is_empty() {
                    if let Some(first) = keys.get(key) {
                        errors.push(format!(
                            "line {start}: duplicate property '{key}' (first at line {first})"
                        ));
                    } else {
                        keys.insert(key.to_string(), start);
                    }
                }
            }
        }
        index += 1;
    }
    errors
}

fn has_continuation(line: &str) -> bool {
    line.chars().rev().take_while(|ch| *ch == '\\').count() % 2 == 1
}

fn first_separator(body: &str) -> Option<usize> {
    let mut escaped = false;
    for (index, ch) in body.char_indices() {
        if escaped {
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '=' || ch == ':' {
            return Some(index);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_properties() {
        assert!(validate("# comment\napp.name = dev\nurl: https://example.com\n").is_empty());
        assert!(validate("key = part \\\n  continued\n").is_empty());
        assert_eq!(validate("= value\n").len(), 1);
        assert_eq!(validate("key = value \\\n").len(), 1);
        assert_eq!(validate("key = one\nkey = two\n").len(), 1);
    }
}
