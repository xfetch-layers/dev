// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashMap;

pub(super) fn validate(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let mut labels: HashMap<String, usize> = HashMap::new();
    let mut references: Vec<(String, usize)> = Vec::new();
    let mut braces = 0usize;
    let mut brace_line = 1usize;
    let mut environments: Vec<(String, usize)> = Vec::new();
    let bytes = text.as_bytes();
    let mut index = 0;
    let mut line = 1usize;

    while index < bytes.len() {
        match bytes[index] {
            b'\n' => {
                line += 1;
                index += 1;
            }
            b'%' => {
                while index < bytes.len() && bytes[index] != b'\n' {
                    index += 1;
                }
            }
            b'\\' => {
                if index + 1 >= bytes.len() {
                    index += 1;
                    continue;
                }
                let mut command_end = index + 1;
                while command_end < bytes.len() && bytes[command_end].is_ascii_alphabetic() {
                    command_end += 1;
                }
                let command = &text[index + 1..command_end];
                if text[index..].starts_with("\\begin{") || text[index..].starts_with("\\end{") {
                    let is_begin = text[index..].starts_with("\\begin{");
                    let name_start = index + if is_begin { 7 } else { 5 };
                    if let Some(relative) = text[name_start..].find('}') {
                        let name = text[name_start..name_start + relative].to_string();
                        if is_begin {
                            environments.push((name, line));
                        } else {
                            match environments.pop() {
                                Some((open, _)) if open == name => {}
                                Some((open, open_line)) => errors.push(format!(
                                    "line {line}: \\end{{{name}}} closes \\begin{{{open}}} from line {open_line}"
                                )),
                                None => errors.push(format!(
                                    "line {line}: \\end{{{name}}} without matching \\begin"
                                )),
                            }
                        }
                        index = name_start + relative + 1;
                        continue;
                    }
                }
                if matches!(
                    command,
                    "label"
                        | "ref"
                        | "eqref"
                        | "pageref"
                        | "autoref"
                        | "vref"
                        | "cref"
                        | "Cref"
                        | "nameref"
                ) {
                    let mut cursor = command_end;
                    if bytes.get(cursor) == Some(&b'*') {
                        cursor += 1;
                    }
                    while cursor < bytes.len() && matches!(bytes[cursor], b' ' | b'\t') {
                        cursor += 1;
                    }
                    if bytes.get(cursor) == Some(&b'{')
                        && let Some(relative) = text[cursor + 1..].find('}')
                    {
                        let name = text[cursor + 1..cursor + 1 + relative].trim().to_string();
                        if name.is_empty() {
                            errors.push(format!("line {line}: \\{command}{{}} has an empty name"));
                        } else if command == "label" {
                            if let Some(first) = labels.get(&name) {
                                errors.push(format!(
                                    "line {line}: duplicate label '{name}' (first at line {first})"
                                ));
                            } else {
                                labels.insert(name, line);
                            }
                        } else {
                            references.push((name, line));
                        }
                        index = cursor + 1 + relative + 1;
                        continue;
                    }
                }
                index += 2;
            }
            b'{' => {
                if braces == 0 {
                    brace_line = line;
                }
                braces += 1;
                index += 1;
            }
            b'}' => {
                if braces == 0 {
                    errors.push(format!("line {line}: unmatched closing brace"));
                } else {
                    braces -= 1;
                }
                index += 1;
            }
            _ => index += 1,
        }
    }

    if braces > 0 {
        errors.push(format!("line {brace_line}: unclosed brace"));
    }
    for (name, open_line) in environments {
        errors.push(format!("line {open_line}: unclosed \\begin{{{name}}}"));
    }
    for (name, line) in references {
        if !labels.contains_key(&name) {
            errors.push(format!(
                "line {line}: unresolved reference to label '{name}'"
            ));
        }
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_tex() {
        assert!(
            validate(
                "\\documentclass{article}\n\\begin{document}\nText \\textbf{ok}.\n\\end{document}\n"
            )
            .is_empty()
        );
        assert_eq!(
            validate("\\begin{document}\ntext\n\\end{itemize}\n").len(),
            1
        );
        assert_eq!(validate("\\begin{document}\ntext\n").len(), 1);
        assert_eq!(validate("unclosed { brace\n").len(), 1);
        assert!(validate("escaped \\{ is fine % } comment\n").is_empty());
        assert!(validate("\\label{sec:intro}\\section{Intro}\\ref{sec:intro}\n").is_empty());
        assert_eq!(validate("\\label{a}\\label{a}\n").len(), 1);
        assert_eq!(validate("\\label{a}\\ref{b}\n").len(), 1);
    }
}
