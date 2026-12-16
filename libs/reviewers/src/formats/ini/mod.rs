// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashSet;

pub(super) fn validate(text: &str) -> Vec<String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut errors = Vec::new();
    let mut section = String::new();
    let mut seen: Vec<(String, HashSet<String>)> = vec![(String::new(), HashSet::new())];
    let mut current_set = 0usize;
    for (index, raw) in text.lines().enumerate() {
        let line_no = index + 1;
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with(';') || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with('[') {
            if !trimmed.ends_with(']') {
                errors.push(format!("line {line_no}: unclosed section header"));
                continue;
            }
            let name = trimmed[1..trimmed.len() - 1].trim();
            if name.is_empty() {
                errors.push(format!("line {line_no}: empty section name"));
                continue;
            }
            section = name.to_string();
            if let Some(index) = seen.iter().position(|(name, _)| name == &section) {
                current_set = index;
            } else {
                seen.push((section.clone(), HashSet::new()));
                current_set = seen.len() - 1;
            }
            continue;
        }
        let Some(separator) = find_separator(trimmed) else {
            if raw.starts_with([' ', '\t']) && !section.is_empty() {
                continue;
            }
            errors.push(format!("line {line_no}: expected key = value"));
            continue;
        };
        let key = trimmed[..separator].trim();
        let value = trimmed[separator + 1..].trim();
        if key.is_empty() {
            errors.push(format!("line {line_no}: empty key"));
            continue;
        }
        if !quotes_balanced(value) {
            errors.push(format!("line {line_no}: unbalanced quotes in value"));
        }
        if !seen[current_set].1.insert(key.to_string()) {
            errors.push(format!(
                "line {line_no}: duplicate key '{key}' in section '{}'",
                if section.is_empty() { "root" } else { &section }
            ));
        }
    }
    errors
}

fn find_separator(text: &str) -> Option<usize> {
    let mut quote: Option<char> = None;
    for (index, ch) in text.char_indices() {
        if let Some(active) = quote {
            if ch == active {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '=' | ':' => return Some(index),
            _ => {}
        }
    }
    None
}

fn quotes_balanced(value: &str) -> bool {
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for ch in value.chars() {
        if let Some(active) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == active {
                quote = None;
            }
        } else if matches!(ch, '"' | '\'') {
            quote = Some(ch);
        }
    }
    quote.is_none()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_ini() {
        assert!(validate("[core]\nname = dev\n").is_empty());
        assert_eq!(validate("[core\nname = dev\n").len(), 1);
        assert_eq!(validate("[core]\nname = dev\nname = other\n").len(), 1);
        assert_eq!(validate("[core]\nbroken line\n").len(), 1);
    }
}
