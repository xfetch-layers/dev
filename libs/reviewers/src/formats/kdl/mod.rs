// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

pub(super) fn validate(text: &str) -> Vec<String> {
    let mut scanner = Scanner::new(text);
    match scanner.scan() {
        Ok(()) => Vec::new(),
        Err(err) => vec![format!("KDL: {err}")],
    }
}

struct Scanner {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    delimiters: Vec<(char, usize)>,
}

impl Scanner {
    fn new(text: &str) -> Self {
        Self {
            chars: text.chars().collect(),
            pos: 0,
            line: 1,
            delimiters: Vec::new(),
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<char> {
        self.chars.get(self.pos + offset).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += 1;
        if ch == '\n' {
            self.line += 1;
        }
        Some(ch)
    }

    fn error<T>(&self, message: impl Into<String>) -> Result<T, String> {
        Err(format!("line {}: {}", self.line, message.into()))
    }

    fn scan(&mut self) -> Result<(), String> {
        let mut at_line_start = true;
        while let Some(ch) = self.peek() {
            if ch == '\n' {
                self.bump();
                at_line_start = true;
                continue;
            }
            if ch.is_whitespace() {
                self.bump();
                continue;
            }
            if ch == '/' && self.peek_at(1) == Some('/') {
                while self.peek().is_some_and(|ch| ch != '\n') {
                    self.bump();
                }
                continue;
            }
            if ch == '/' && self.peek_at(1) == Some('*') {
                let start_line = self.line;
                self.bump();
                self.bump();
                let mut depth = 1usize;
                while depth > 0 {
                    let Some(ch) = self.bump() else {
                        return Err(format!("line {start_line}: unclosed block comment"));
                    };
                    if ch == '/' && self.peek() == Some('*') {
                        self.bump();
                        depth += 1;
                    } else if ch == '*' && self.peek() == Some('/') {
                        self.bump();
                        depth -= 1;
                    }
                }
                continue;
            }
            if ch == '/' && self.peek_at(1) == Some('-') && self.peek_at(2) == Some('-') {
                while self.peek().is_some_and(|ch| ch != '\n') {
                    self.bump();
                }
                continue;
            }
            if ch == '"' {
                self.scan_string()?;
                at_line_start = false;
                continue;
            }
            if ch == '#' && self.peek_at(1) == Some('"') {
                self.scan_raw_string()?;
                at_line_start = false;
                continue;
            }
            if ch == '(' && at_line_start && self.looks_like_type_annotation() {
                self.scan_type_annotation()?;
                at_line_start = false;
                continue;
            }
            if matches!(ch, '{' | '(') {
                self.delimiters.push((ch, self.line));
                self.bump();
                at_line_start = true;
                continue;
            }
            if ch == '}' || ch == ')' {
                let expected = if ch == '}' { '{' } else { '(' };
                let Some((open, line)) = self.delimiters.pop() else {
                    return self.error(format!("unexpected '{ch}'"));
                };
                if open != expected {
                    return self.error(format!(
                        "'{ch}' does not match '{open}' opened at line {line}"
                    ));
                }
                self.bump();
                at_line_start = true;
                continue;
            }
            if ch == ';' {
                self.bump();
                at_line_start = true;
                continue;
            }
            self.bump();
            at_line_start = false;
        }
        if let Some((open, line)) = self.delimiters.last() {
            return Err(format!("line {line}: unclosed '{open}'"));
        }
        Ok(())
    }

    fn looks_like_type_annotation(&self) -> bool {
        let mut offset = 1usize;
        while let Some(ch) = self.peek_at(offset) {
            if ch == ')' {
                return self
                    .peek_at(offset + 1)
                    .is_some_and(|next| !next.is_whitespace());
            }
            if ch.is_alphanumeric() || matches!(ch, '_' | '-' | ':' | '.' | '<' | '>') {
                offset += 1;
            } else {
                return false;
            }
        }
        false
    }

    fn scan_type_annotation(&mut self) -> Result<(), String> {
        let start_line = self.line;
        self.bump();
        while let Some(ch) = self.bump() {
            if ch == ')' {
                return Ok(());
            }
            if ch == '\n' {
                break;
            }
        }
        Err(format!("line {start_line}: unclosed type annotation"))
    }

    fn scan_string(&mut self) -> Result<(), String> {
        let start_line = self.line;
        self.bump();
        let mut escaped = false;
        while let Some(ch) = self.bump() {
            if escaped {
                escaped = false;
                continue;
            }
            match ch {
                '\\' => escaped = true,
                '"' => return Ok(()),
                '\n' => return Err(format!("line {start_line}: unclosed string")),
                _ => {}
            }
        }
        Err(format!("line {start_line}: unclosed string"))
    }

    fn scan_raw_string(&mut self) -> Result<(), String> {
        let start_line = self.line;
        let mut hashes = 0usize;
        while self.peek() == Some('#') {
            hashes += 1;
            self.bump();
        }
        if self.peek() != Some('"') {
            return self.error("invalid raw string");
        }
        self.bump();
        while let Some(ch) = self.bump() {
            if ch == '"' {
                let mut count = 0usize;
                while count < hashes && self.peek() == Some('#') {
                    self.bump();
                    count += 1;
                }
                if count == hashes {
                    return Ok(());
                }
            }
        }
        Err(format!("line {start_line}: unclosed raw string"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_kdl() {
        assert!(validate("window-rule {\n  opacity 0.9\n}\n").is_empty());
        assert_eq!(validate("window-rule {\n").len(), 1);
        assert!(validate("node \"value\" 1 2.5 // comment\n").is_empty());
        assert_eq!(validate("node \"unclosed\n").len(), 1);
    }
}
