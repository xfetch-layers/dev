// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashSet;

pub(super) fn validate(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let mut stack: Vec<(String, usize)> = Vec::new();
    let mut anchors: HashSet<String> = HashSet::new();
    let mut references: Vec<(String, usize)> = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line_number = index + 1;
        let trimmed = line.trim();
        collect_anchors(line, trimmed, line_number, &mut anchors, &mut errors);
        collect_references(line, line_number, &mut references);
        if stack
            .last()
            .is_some_and(|(delimiter, _)| delimiter == "////")
        {
            if trimmed == "////" {
                stack.pop();
            }
            continue;
        }
        let Some(delimiter) = block_delimiter(trimmed) else {
            continue;
        };
        if stack.last().is_some_and(|(open, _)| open == &delimiter) {
            stack.pop();
        } else {
            stack.push((delimiter, line_number));
        }
    }
    for (delimiter, line) in stack {
        errors.push(format!("line {line}: unclosed block '{delimiter}'"));
    }
    for (target, line) in references {
        if !anchors.contains(&target) {
            errors.push(format!("line {line}: unresolved reference '{target}'"));
        }
    }
    errors
}

fn collect_anchors(
    line: &str,
    trimmed: &str,
    line_number: usize,
    anchors: &mut HashSet<String>,
    errors: &mut Vec<String>,
) {
    let bytes = line.as_bytes();
    let mut index = 0;
    while index + 1 < bytes.len() {
        if &bytes[index..index + 2] == b"[["
            && let Some(relative) = bytes[index + 2..]
                .windows(2)
                .position(|window| window == b"]]")
        {
            let content = &line[index + 2..index + 2 + relative];
            let id = content.split(',').next().unwrap_or("").trim();
            if !id.is_empty() {
                record_anchor(id, line_number, anchors, errors);
            }
            index += 2 + relative + 2;
            continue;
        }
        index += 1;
    }
    if let Some(rest) = trimmed.strip_prefix("[#")
        && let Some((id, _)) = rest.split_once(']')
    {
        let id = id.trim();
        if !id.is_empty() {
            record_anchor(id, line_number, anchors, errors);
        }
    }
}

fn record_anchor(
    id: &str,
    line_number: usize,
    anchors: &mut HashSet<String>,
    errors: &mut Vec<String>,
) {
    if !anchors.insert(id.to_string()) {
        errors.push(format!("line {line_number}: duplicate anchor '{id}'"));
    }
}

fn collect_references(line: &str, line_number: usize, references: &mut Vec<(String, usize)>) {
    let bytes = line.as_bytes();
    let mut index = 0;
    while index + 1 < bytes.len() {
        if &bytes[index..index + 2] == b"<<"
            && let Some(relative) = bytes[index + 2..]
                .windows(2)
                .position(|window| window == b">>")
        {
            let content = &line[index + 2..index + 2 + relative];
            let target = content.split(',').next().unwrap_or("").trim();
            if !target.is_empty() {
                references.push((target.to_string(), line_number));
            }
            index += 2 + relative + 2;
            continue;
        }
        if bytes[index..].starts_with(b"xref:") {
            let mut end = index + 5;
            while end < bytes.len() && !bytes[end].is_ascii_whitespace() && bytes[end] != b'[' {
                end += 1;
            }
            let target = line[index + 5..end].trim();
            if !target.is_empty() {
                references.push((target.to_string(), line_number));
            }
            index = end;
            continue;
        }
        index += 1;
    }
}

fn block_delimiter(line: &str) -> Option<String> {
    if line.starts_with("|===") {
        return Some("|===".to_string());
    }
    let first = line.chars().next()?;
    if !matches!(first, '-' | '.' | '*' | '_' | '+' | '/' | '=') {
        return None;
    }
    if line.chars().count() >= 4 && line.chars().all(|ch| ch == first) {
        Some(line.to_string())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_adoc() {
        assert!(validate("= Title\n\n----\ncode\n----\n").is_empty());
        assert_eq!(validate("----\ncode\n").len(), 1);
        assert!(validate("////\n----\n////\n").is_empty());
        assert!(validate("[[intro]]\nSee <<intro>> and xref:intro[Intro].\n").is_empty());
        assert_eq!(validate("[[intro]]\n[[intro]]\n").len(), 1);
        assert_eq!(validate("See <<missing>>.\n").len(), 1);
    }
}
