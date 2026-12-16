// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

pub(super) fn validate(text: &str) -> Vec<String> {
    super::csv::validate_with(text, b'\t')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_tsv() {
        assert!(validate("id\tname\n1\tdev\n").is_empty());
        assert_eq!(validate("id\tname\n1\n").len(), 1);
    }
}
