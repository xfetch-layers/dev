// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

pub(super) fn validate(text: &str) -> Vec<String> {
    let stripped = match strip_comments(text) {
        Ok(stripped) => stripped,
        Err(err) => return vec![format!("JSONC: {err}")],
    };
    match super::json::parse_value(&stripped, false) {
        Ok(_) => Vec::new(),
        Err(err) => vec![format!("JSONC: {err}")],
    }
}

fn strip_comments(text: &str) -> Result<String, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut output = String::new();
    let mut index = 0;
    let mut in_string = false;
    let mut escaped = false;
    let mut line = 1usize;
    while index < chars.len() {
        let ch = chars[index];
        if in_string {
            output.push(ch);
            if ch == '\n' {
                line += 1;
            }
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            index += 1;
            continue;
        }
        if ch == '"' {
            in_string = true;
            output.push(ch);
            index += 1;
            continue;
        }
        if ch == '/' && chars.get(index + 1) == Some(&'/') {
            while index < chars.len() && chars[index] != '\n' {
                index += 1;
            }
            continue;
        }
        if ch == '/' && chars.get(index + 1) == Some(&'*') {
            let start_line = line;
            index += 2;
            let mut closed = false;
            while index + 1 < chars.len() {
                if chars[index] == '\n' {
                    line += 1;
                    output.push('\n');
                }
                if chars[index] == '*' && chars[index + 1] == '/' {
                    index += 2;
                    closed = true;
                    break;
                }
                index += 1;
            }
            if !closed {
                return Err(format!("line {start_line}: unclosed comment"));
            }
            continue;
        }
        if ch == '\n' {
            line += 1;
        }
        output.push(ch);
        index += 1;
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_jsonc() {
        assert!(validate("{ // comment\n \"a\": 1\n}").is_empty());
        assert_eq!(validate("{\"a\": /* open").len(), 1);
        assert_eq!(validate("{\"a\": \"// not comment\"}").len(), 0);
    }
}
