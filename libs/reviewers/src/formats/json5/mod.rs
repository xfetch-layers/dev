// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

pub(super) fn validate(text: &str) -> Vec<String> {
    match super::json::parse_value(text, true) {
        Ok(_) => Vec::new(),
        Err(err) => vec![format!("JSON5: {err}")],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_json5() {
        assert!(validate("{ // comment\n  key: 'value', }\n").is_empty());
        assert_eq!(validate("{ key: }").len(), 1);
        assert!(validate("{ hex: 0x10, list: [1, 2,], value: Infinity }").is_empty());
    }
}
