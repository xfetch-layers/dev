// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

pub(super) fn validate(text: &str) -> Vec<String> {
    let mut scanner = Scanner::new(text);
    match scanner.scan() {
        Ok(()) => Vec::new(),
        Err(err) => vec![format!("HCL: {err}")],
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
        while let Some(ch) = self.peek() {
            if ch == '#' || (ch == '/' && self.peek_at(1) == Some('/')) {
                while self.peek().is_some_and(|ch| ch != '\n') {
                    self.bump();
                }
                continue;
            }
            if ch == '/' && self.peek_at(1) == Some('*') {
                let start_line = self.line;
                self.bump();
                self.bump();
                let mut closed = false;
                while let Some(ch) = self.bump() {
                    if ch == '*' && self.peek() == Some('/') {
                        self.bump();
                        closed = true;
                        break;
                    }
                }
                if !closed {
                    return Err(format!("line {start_line}: unclosed block comment"));
                }
                continue;
            }
            if ch == '"' {
                self.scan_string()?;
                continue;
            }
            if ch == '<' && self.peek_at(1) == Some('<') && self.scan_heredoc()? {
                continue;
            }
            if matches!(ch, '{' | '[' | '(') {
                self.delimiters.push((ch, self.line));
                self.bump();
                continue;
            }
            if matches!(ch, '}' | ']' | ')') {
                let expected = match ch {
                    '}' => '{',
                    ']' => '[',
                    _ => '(',
                };
                let Some((open, line)) = self.delimiters.pop() else {
                    return self.error(format!("unexpected '{ch}'"));
                };
                if open != expected {
                    return self.error(format!(
                        "'{ch}' does not match '{open}' opened at line {line}"
                    ));
                }
                self.bump();
                continue;
            }
            self.bump();
        }
        if let Some((open, line)) = self.delimiters.last() {
            return Err(format!("line {line}: unclosed '{open}'"));
        }
        Ok(())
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

    fn scan_heredoc(&mut self) -> Result<bool, String> {
        let save = (self.pos, self.line);
        self.bump();
        self.bump();
        let indented = if self.peek() == Some('-') {
            self.bump();
            true
        } else {
            false
        };
        let mut marker = String::new();
        while let Some(ch) = self.peek() {
            if ch.is_alphanumeric() || ch == '_' {
                marker.push(ch);
                self.bump();
            } else {
                break;
            }
        }
        if marker.is_empty() {
            self.pos = save.0;
            self.line = save.1;
            return Ok(false);
        }
        while self.peek().is_some_and(|ch| ch != '\n') {
            self.bump();
        }
        if self.peek() == Some('\n') {
            self.bump();
        }
        let start_line = save.1;
        loop {
            if self.pos >= self.chars.len() {
                return Err(format!("line {start_line}: unclosed heredoc '{marker}'"));
            }
            let line_start = self.pos;
            while self.peek().is_some_and(|ch| ch != '\n') {
                self.bump();
            }
            let content: String = self.chars[line_start..self.pos].iter().collect();
            if self.peek() == Some('\n') {
                self.bump();
            }
            let candidate = content.trim_end_matches('\r');
            let matched = if indented {
                candidate.trim() == marker
            } else {
                candidate == marker
            };
            if matched {
                return Ok(true);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_hcl() {
        assert!(validate("resource \"null_resource\" \"example\" {\n  count = 1\n}\n").is_empty());
        assert_eq!(validate("resource \"null_resource\" {\n").len(), 1);
        assert_eq!(validate("value = \"unclosed\n").len(), 1);
        assert!(validate("text = <<EOF\nhello\nEOF\n").is_empty());
        assert_eq!(validate("text = <<EOF\nhello\n").len(), 1);
    }
}
