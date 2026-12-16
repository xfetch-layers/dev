// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashMap;

pub(super) fn validate(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let mut keys: HashMap<String, usize> = HashMap::new();
    let mut open_quote: Option<(char, usize)> = None;
    for (index, raw) in text.lines().enumerate() {
        let line_number = index + 1;
        let line = raw.trim();
        if let Some((quote, _start)) = open_quote {
            if closes_quote(line, quote) {
                open_quote = None;
            }
            continue;
        }
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line
            .strip_prefix("export ")
            .map(str::trim_start)
            .unwrap_or(line);
        let Some((key, rest)) = line.split_once('=') else {
            errors.push(format!("line {line_number}: expected KEY=VALUE"));
            continue;
        };
        let key = key.trim_end();
        if !is_valid_key(key) {
            errors.push(format!("line {line_number}: invalid variable name '{key}'"));
        } else if let Some(first) = keys.get(key) {
            errors.push(format!(
                "line {line_number}: duplicate variable '{key}' (first at line {first})"
            ));
        } else {
            keys.insert(key.to_string(), line_number);
        }
        let value = rest.trim_start();
        if let Some(quote) = value.chars().next().filter(|ch| *ch == '"' || *ch == '\'')
            && !closes_quote(&value[quote.len_utf8()..], quote)
        {
            open_quote = Some((quote, line_number));
        }
    }
    if let Some((quote, start)) = open_quote {
        errors.push(format!("line {start}: unclosed {quote} quote"));
    }
    errors
}

fn is_valid_key(key: &str) -> bool {
    let mut chars = key.chars();
    match chars.next() {
        Some(ch) if ch == '_' || ch.is_ascii_alphabetic() => {}
        _ => return false,
    }
    chars.all(|ch| ch == '_' || ch.is_ascii_alphanumeric())
}

fn closes_quote(text: &str, quote: char) -> bool {
    let mut escaped = false;
    for ch in text.chars() {
        if escaped {
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == quote {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_env() {
        assert!(validate("# comment\nexport APP_ENV=dev\nPORT=\"8080\"\n").is_empty());
        assert!(validate("KEY='multi\nline'\n").is_empty());
        assert_eq!(validate("1BAD=value\n").len(), 1);
        assert_eq!(validate("NO_SEPARATOR\n").len(), 1);
        assert_eq!(validate("KEY=\"open\n").len(), 1);
        assert_eq!(validate("KEY=one\nexport KEY=two\n").len(), 1);
    }
}
