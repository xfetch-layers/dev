// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashMap;

pub(super) fn validate(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let mut stack: Vec<(String, usize)> = Vec::new();
    let mut anchors: HashMap<String, usize> = HashMap::new();
    let mut references: Vec<(String, usize)> = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line_number = index + 1;
        let trimmed = line.trim_start();
        let lower = trimmed.to_ascii_lowercase();
        collect_anchors_and_references(
            line,
            trimmed,
            line_number,
            &mut anchors,
            &mut references,
            &mut errors,
        );
        if let Some(rest) = lower.strip_prefix("#+begin_") {
            let name = rest.split_whitespace().next().unwrap_or("");
            if name.is_empty() {
                errors.push(format!("line {line_number}: block name is empty"));
            } else {
                stack.push((name.to_string(), line_number));
            }
        } else if let Some(rest) = lower.strip_prefix("#+end_") {
            let name = rest.split_whitespace().next().unwrap_or("");
            match stack.pop() {
                Some((open, _)) if open == name => {}
                Some((open, open_line)) => errors.push(format!(
                    "line {line_number}: end '{name}' does not match begin '{open}' from line {open_line}"
                )),
                None => errors.push(format!(
                    "line {line_number}: end '{name}' without matching begin"
                )),
            }
        }
    }
    for (name, line) in stack {
        errors.push(format!("line {line}: unclosed block '{name}'"));
    }
    for (target, line) in references {
        if !anchors.contains_key(&target) {
            errors.push(format!("line {line}: unresolved internal link '#{target}'"));
        }
    }
    errors
}

fn collect_anchors_and_references(
    line: &str,
    trimmed: &str,
    line_number: usize,
    anchors: &mut HashMap<String, usize>,
    references: &mut Vec<(String, usize)>,
    errors: &mut Vec<String>,
) {
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("#+name:") {
        let name = trimmed[7..].trim();
        record_anchor(name, line_number, anchors, errors);
    }
    if lower.starts_with(":custom_id:") {
        let id = trimmed[11..].trim();
        record_anchor(id, line_number, anchors, errors);
    }
    let bytes = line.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index..].starts_with(b"<<")
            && let Some(relative) = bytes[index + 2..]
                .windows(2)
                .position(|window| window == b">>")
        {
            let target = &line[index + 2..index + 2 + relative];
            let target = target.trim().trim_matches('<').trim_matches('>').trim();
            record_anchor(target, line_number, anchors, errors);
            index += 2 + relative + 2;
            continue;
        }
        if bytes[index..].starts_with(b"[[")
            && let Some(relative) = bytes[index + 2..].iter().position(|byte| *byte == b']')
        {
            let target = line[index + 2..index + 2 + relative].trim();
            if let Some(id) = target.strip_prefix('#')
                && !id.is_empty()
            {
                references.push((id.to_string(), line_number));
            }
            index += 2 + relative + 1;
            continue;
        }
        index += 1;
    }
}

fn record_anchor(
    name: &str,
    line_number: usize,
    anchors: &mut HashMap<String, usize>,
    errors: &mut Vec<String>,
) {
    let name = name.trim();
    if name.is_empty() {
        return;
    }
    if let Some(first) = anchors.get(name) {
        errors.push(format!(
            "line {line_number}: duplicate anchor '{name}' (first at line {first})"
        ));
    } else {
        anchors.insert(name.to_string(), line_number);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_org() {
        assert!(validate("* Title\n#+BEGIN_SRC rust\nfn main() {}\n#+END_SRC\n").is_empty());
        assert_eq!(validate("#+BEGIN_QUOTE\ntext\n").len(), 1);
        assert_eq!(validate("#+END_SRC\n").len(), 1);
        assert!(
            validate(
                "* Heading\n:PROPERTIES:\n:CUSTOM_ID: intro\n:END:\n[[#intro][go]]\n<<spot>>\n#+NAME: table\n"
            )
            .is_empty()
        );
        assert_eq!(validate(":CUSTOM_ID: a\n:CUSTOM_ID: a\n").len(), 1);
        assert_eq!(validate("<<a>>\n<<a>>\n").len(), 1);
        assert_eq!(validate("[[#missing][go]]\n").len(), 1);
    }
}
