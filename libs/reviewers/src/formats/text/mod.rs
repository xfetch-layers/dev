// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

pub(super) fn validate(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.chars().any(|ch| ch.is_control() && ch != '\t') {
            errors.push(format!("line {}: control character", index + 1));
        }
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_text() {
        assert!(validate("plain text\nwith\ttab\n").is_empty());
        assert_eq!(validate("bad\u{0007}bell\n").len(), 1);
    }
}
