// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

pub(super) fn validate(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Err(err) = super::json::parse_value(trimmed, false) {
            errors.push(format!("line {}: JSON: {err}", index + 1));
        }
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_json_lines() {
        assert!(validate("{\"a\":1}\n\n{\"b\":2}\n").is_empty());
        assert_eq!(validate("{\"a\":1}\n{\"b\":\n").len(), 1);
    }
}
