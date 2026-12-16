// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashMap;

const ADORNMENTS: &str = "!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~";

pub(super) fn validate(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let mut labels: HashMap<String, usize> = HashMap::new();
    let mut references: Vec<(String, usize)> = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    for (index, line) in lines.iter().enumerate() {
        let line_number = index + 1;
        let trimmed = line.trim();
        if let Some(label) = trimmed
            .strip_prefix(".. _")
            .and_then(|rest| rest.split(':').next())
        {
            let label = normalize(label);
            if !label.is_empty() {
                if let Some(first) = labels.get(&label) {
                    errors.push(format!(
                        "line {line_number}: duplicate label '{label}' (first at line {first})"
                    ));
                } else {
                    labels.insert(label, line_number);
                }
            }
        }
        collect_references(line, line_number, &mut references);
    }
    for (label, line) in references {
        if !labels.contains_key(&label) {
            errors.push(format!("line {line}: unresolved reference '{label}'"));
        }
    }
    for (index, line) in lines.iter().enumerate().skip(1) {
        let trimmed = line.trim();
        if !is_adornment(trimmed) {
            continue;
        }
        let previous = lines[index - 1].trim();
        if previous.is_empty()
            || is_adornment(previous)
            || previous.starts_with(".. ")
            || previous.starts_with('.')
        {
            continue;
        }
        let width = trimmed.chars().count();
        let title_width = previous.chars().count();
        if width < title_width {
            errors.push(format!(
                "line {}: title underline is shorter than the title",
                index + 1
            ));
        }
    }
    errors
}

fn normalize(label: &str) -> String {
    label
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase()
}

fn collect_references(line: &str, line_number: usize, references: &mut Vec<(String, usize)>) {
    let bytes = line.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index..].starts_with(b":ref:`")
            && let Some(relative) = bytes[index + 6..].iter().position(|byte| *byte == b'`')
        {
            let content = &line[index + 6..index + 6 + relative];
            let target = content
                .rsplit_once('<')
                .and_then(|(_, rest)| rest.strip_suffix('>'))
                .unwrap_or(content);
            let label = normalize(target);
            if !label.is_empty() {
                references.push((label, line_number));
            }
            index += 6 + relative + 1;
            continue;
        }
        if bytes[index] == b'_'
            && index > 0
            && bytes
                .get(index + 1)
                .is_none_or(|byte| !byte.is_ascii_alphanumeric() && *byte != b'_')
            && bytes
                .get(index.wrapping_sub(1))
                .is_some_and(u8::is_ascii_alphanumeric)
            && bytes.get(index.wrapping_sub(2)) != Some(&b'\\')
        {
            let mut start = index;
            while start > 0
                && (bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'-')
            {
                start -= 1;
            }
            let label = normalize(&line[start..index]);
            if !label.is_empty() {
                references.push((label, line_number));
            }
        }
        index += 1;
    }
}

fn is_adornment(line: &str) -> bool {
    let Some(first) = line.chars().next() else {
        return false;
    };
    ADORNMENTS.contains(first) && line.chars().count() >= 2 && line.chars().all(|ch| ch == first)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_rst() {
        assert!(validate("Title\n=====\n\nBody\n").is_empty());
        assert_eq!(validate("Long Title\n====\n").len(), 1);
        assert!(validate("Title\n=====\n\n----\n").is_empty());
        assert!(validate(".. _target:\n\nSee target_.\n").is_empty());
        assert_eq!(validate(".. _a:\n.. _a:\n").len(), 1);
        assert_eq!(validate("See missing_.\n").len(), 1);
        assert_eq!(validate(":ref:`missing`\n").len(), 1);
    }
}
