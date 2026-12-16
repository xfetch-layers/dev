// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashMap;

pub(super) fn validate(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let mut stack: Vec<(u8, usize)> = Vec::new();
    let mut labels: HashMap<String, usize> = HashMap::new();
    let mut references: Vec<(String, usize)> = Vec::new();
    let bytes = text.as_bytes();
    let mut index = 0;
    let mut line = 1usize;

    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'\n' {
            line += 1;
            index += 1;
            continue;
        }
        if byte == b'"' {
            let start_line = line;
            index += 1;
            let mut closed = false;
            while index < bytes.len() {
                match bytes[index] {
                    b'\\' => index += 2,
                    b'"' => {
                        index += 1;
                        closed = true;
                        break;
                    }
                    b'\n' => {
                        line += 1;
                        index += 1;
                    }
                    _ => index += 1,
                }
            }
            if !closed {
                errors.push(format!("line {start_line}: unclosed string"));
            }
            continue;
        }
        if byte == b'/' && index + 1 < bytes.len() && bytes[index + 1] == b'/' {
            while index < bytes.len() && bytes[index] != b'\n' {
                index += 1;
            }
            continue;
        }
        if byte == b'/' && index + 1 < bytes.len() && bytes[index + 1] == b'*' {
            let start_line = line;
            index += 2;
            let mut closed = false;
            while index + 1 < bytes.len() {
                if bytes[index] == b'*' && bytes[index + 1] == b'/' {
                    index += 2;
                    closed = true;
                    break;
                }
                if bytes[index] == b'\n' {
                    line += 1;
                }
                index += 1;
            }
            if !closed {
                errors.push(format!("line {start_line}: unclosed block comment"));
                index = bytes.len();
            }
            continue;
        }
        match byte {
            b'(' | b'[' | b'{' => stack.push((byte, line)),
            b')' | b']' | b'}' => {
                let expected = match byte {
                    b')' => b'(',
                    b']' => b'[',
                    _ => b'{',
                };
                match stack.pop() {
                    Some((open, _)) if open == expected => {}
                    Some((open, open_line)) => errors.push(format!(
                        "line {line}: closing {} does not match {} from line {open_line}",
                        byte as char, open as char
                    )),
                    None => {
                        errors.push(format!("line {line}: unexpected closing {}", byte as char))
                    }
                }
            }
            b'<' => {
                if let Some((label, end)) = parse_label(text, index) {
                    if let Some(first) = labels.get(&label) {
                        errors.push(format!(
                            "line {line}: duplicate label '<{label}>' (first at line {first})"
                        ));
                    } else {
                        labels.insert(label, line);
                    }
                    index = end;
                    continue;
                }
            }
            b'@' => {
                let previous = index
                    .checked_sub(1)
                    .and_then(|offset| bytes.get(offset))
                    .copied();
                if !previous.is_some_and(|byte| byte.is_ascii_alphanumeric() || byte == b'.') {
                    let mut end = index + 1;
                    while end < bytes.len() && is_label_char(bytes[end]) {
                        end += 1;
                    }
                    if end > index + 1 {
                        let mut label = text[index + 1..end].to_string();
                        while label.ends_with(['.', ':', '-', '_']) {
                            label.pop();
                            end -= 1;
                        }
                        if !label.is_empty() {
                            references.push((label, line));
                            index = end;
                            continue;
                        }
                    }
                }
            }
            _ => {}
        }
        index += 1;
    }

    for (open, open_line) in stack {
        errors.push(format!("line {open_line}: unclosed {}", open as char));
    }
    for (label, line) in references {
        if !labels.contains_key(&label) {
            errors.push(format!("line {line}: unresolved reference '@{label}'"));
        }
    }
    errors
}

fn parse_label(text: &str, start: usize) -> Option<(String, usize)> {
    let bytes = text.as_bytes();
    let mut end = start + 1;
    if end >= bytes.len() || !bytes[end].is_ascii_alphabetic() && bytes[end] != b'_' {
        return None;
    }
    while end < bytes.len() && is_label_char(bytes[end]) {
        end += 1;
    }
    if bytes.get(end) != Some(&b'>') || end == start + 1 {
        return None;
    }
    Some((text[start + 1..end].to_string(), end + 1))
}

fn is_label_char(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b':' | b'.')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_typst() {
        assert!(validate("#let title = \"Hello )\"\n= Title\n#text(title) [body]\n").is_empty());
        assert_eq!(validate("#let x = (1, 2]\n").len(), 1);
        assert_eq!(validate("text \"unclosed\n").len(), 1);
        assert!(validate("// comment (\n/* block [ */\n#let x = 1\n").is_empty());
        assert!(validate("= Intro <intro>\nSee @intro.\n").is_empty());
        assert_eq!(validate("<a> <a>\n").len(), 1);
        assert_eq!(validate("@missing\n").len(), 1);
    }
}
