// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::{HashMap, HashSet};

pub(super) fn validate(text: &str) -> Vec<String> {
    let mut parser = Parser::new(text);
    match parser.parse_document() {
        Ok(()) => Vec::new(),
        Err(err) => vec![format!("TOML: {err}")],
    }
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    tables: HashSet<String>,
    keys: HashMap<(usize, Vec<String>), usize>,
    current_context: usize,
    next_context: usize,
}

impl Parser {
    fn new(text: &str) -> Self {
        Self {
            chars: text.chars().collect(),
            pos: 0,
            line: 1,
            tables: HashSet::new(),
            keys: HashMap::new(),
            current_context: 0,
            next_context: 1,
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

    fn skip_inline_ws(&mut self) {
        while matches!(self.peek(), Some(' ') | Some('\t')) {
            self.bump();
        }
    }

    fn skip_comment(&mut self) {
        if self.peek() == Some('#') {
            while self.peek().is_some_and(|ch| ch != '\n') {
                self.bump();
            }
        }
    }

    fn skip_ws_and_newlines(&mut self) {
        loop {
            while self
                .peek()
                .is_some_and(|ch| matches!(ch, ' ' | '\t' | '\n' | '\r'))
            {
                self.bump();
            }
            if self.peek() == Some('#') {
                self.skip_comment();
                continue;
            }
            break;
        }
    }

    fn expect_line_end(&mut self) -> Result<(), String> {
        self.skip_inline_ws();
        self.skip_comment();
        match self.peek() {
            None => Ok(()),
            Some('\n') => {
                self.bump();
                Ok(())
            }
            Some('\r') if self.peek_at(1) == Some('\n') => {
                self.bump();
                self.bump();
                Ok(())
            }
            Some(other) => self.error(format!("unexpected character '{other}' after value")),
        }
    }

    fn parse_document(&mut self) -> Result<(), String> {
        loop {
            self.skip_ws_and_newlines();
            if self.peek().is_none() {
                return Ok(());
            }
            if self.peek() == Some('[') {
                self.parse_header()?;
            } else {
                self.parse_key_value()?;
            }
        }
    }

    fn parse_header(&mut self) -> Result<(), String> {
        self.bump();
        let array_table = self.peek() == Some('[');
        if array_table {
            self.bump();
        }
        self.skip_inline_ws();
        let path = self.parse_key_path()?;
        self.skip_inline_ws();
        if self.peek() != Some(']') {
            return self.error("expected ']' in table header");
        }
        self.bump();
        if array_table {
            if self.peek() != Some(']') {
                return self.error("expected ']]' in array table header");
            }
            self.bump();
        }
        self.expect_line_end()?;
        let key = path.join(".");
        if !array_table && !self.tables.insert(key.clone()) {
            return self.error(format!("duplicate table '[{key}]'"));
        }
        self.current_context = self.next_context;
        self.next_context += 1;
        Ok(())
    }

    fn parse_key_value(&mut self) -> Result<(), String> {
        let line = self.line;
        let path = self.parse_key_path()?;
        self.skip_inline_ws();
        if self.peek() != Some('=') {
            return Err(format!("line {line}: expected '=' after key"));
        }
        self.bump();
        self.skip_inline_ws();
        self.parse_value()?;
        self.expect_line_end()?;
        let entry = self
            .keys
            .entry((self.current_context, path.clone()))
            .or_insert(0);
        *entry += 1;
        if *entry > 1 {
            return Err(format!(
                "line {}: duplicate key '{}'",
                self.line,
                path.join(".")
            ));
        }
        Ok(())
    }

    fn parse_key_path(&mut self) -> Result<Vec<String>, String> {
        let mut parts = Vec::new();
        loop {
            self.skip_inline_ws();
            let part = match self.peek() {
                Some('"') => self.parse_basic_string()?,
                Some('\'') => self.parse_literal_string()?,
                Some(ch) if is_bare_key_char(ch) => {
                    let mut value = String::new();
                    while self.peek().is_some_and(is_bare_key_char) {
                        value.push(self.bump().unwrap());
                    }
                    value
                }
                _ => return self.error("expected key"),
            };
            if part.is_empty() {
                return self.error("empty key");
            }
            parts.push(part);
            self.skip_inline_ws();
            if self.peek() == Some('.') {
                self.bump();
                continue;
            }
            break;
        }
        Ok(parts)
    }

    fn parse_value(&mut self) -> Result<(), String> {
        let Some(ch) = self.peek() else {
            return self.error("expected value");
        };
        match ch {
            '"' => {
                self.parse_basic_string()?;
                Ok(())
            }
            '\'' => {
                self.parse_literal_string()?;
                Ok(())
            }
            '[' => self.parse_array(),
            '{' => self.parse_inline_table(),
            _ => self.parse_scalar(),
        }
    }

    fn parse_basic_string(&mut self) -> Result<String, String> {
        let start_line = self.line;
        let multiline = self.peek_at(1) == Some('"') && self.peek_at(2) == Some('"');
        if multiline {
            self.bump();
            self.bump();
            self.bump();
            if self.peek() == Some('\n') {
                self.bump();
            } else if self.peek() == Some('\r') && self.peek_at(1) == Some('\n') {
                self.bump();
                self.bump();
            }
        } else {
            self.bump();
        }
        let mut value = String::new();
        loop {
            let Some(ch) = self.bump() else {
                return Err(format!("line {start_line}: unclosed string"));
            };
            if ch == '"' {
                if multiline {
                    if self.peek() == Some('"') && self.peek_at(1) == Some('"') {
                        self.bump();
                        self.bump();
                        return Ok(value);
                    }
                } else {
                    return Ok(value);
                }
                value.push(ch);
                continue;
            }
            if ch == '\n' && !multiline {
                return Err(format!("line {start_line}: newline in string"));
            }
            if ch == '\\' {
                let Some(escape) = self.bump() else {
                    return Err(format!("line {start_line}: unclosed string"));
                };
                match escape {
                    '"' => value.push('"'),
                    '\\' => value.push('\\'),
                    'b' => value.push('\u{0008}'),
                    't' => value.push('\t'),
                    'n' => value.push('\n'),
                    'f' => value.push('\u{000c}'),
                    'r' => value.push('\r'),
                    'u' | 'U' => {
                        let digits = if escape == 'u' { 4 } else { 8 };
                        let mut code = 0u32;
                        for _ in 0..digits {
                            let Some(hex) = self.bump() else {
                                return self.error("incomplete unicode escape");
                            };
                            let Some(digit) = hex.to_digit(16) else {
                                return self.error("invalid unicode escape");
                            };
                            code = code.saturating_mul(16) + digit;
                        }
                        if char::from_u32(code).is_none() {
                            return self.error("invalid unicode scalar");
                        }
                    }
                    '\n' if multiline => {}
                    '\r' if multiline => {
                        if self.peek() == Some('\n') {
                            self.bump();
                        }
                    }
                    other => return self.error(format!("invalid escape '\\{other}'")),
                }
                continue;
            }
            value.push(ch);
        }
    }

    fn parse_literal_string(&mut self) -> Result<String, String> {
        let start_line = self.line;
        let multiline = self.peek_at(1) == Some('\'') && self.peek_at(2) == Some('\'');
        if multiline {
            self.bump();
            self.bump();
            self.bump();
            if self.peek() == Some('\n') {
                self.bump();
            } else if self.peek() == Some('\r') && self.peek_at(1) == Some('\n') {
                self.bump();
                self.bump();
            }
        } else {
            self.bump();
        }
        let mut value = String::new();
        loop {
            let Some(ch) = self.bump() else {
                return Err(format!("line {start_line}: unclosed string"));
            };
            if ch == '\'' {
                if multiline {
                    if self.peek() == Some('\'') && self.peek_at(1) == Some('\'') {
                        self.bump();
                        self.bump();
                        return Ok(value);
                    }
                } else {
                    return Ok(value);
                }
            }
            if ch == '\n' && !multiline {
                return Err(format!("line {start_line}: newline in string"));
            }
            value.push(ch);
        }
    }

    fn parse_array(&mut self) -> Result<(), String> {
        self.bump();
        loop {
            self.skip_ws_and_newlines();
            if self.peek() == Some(']') {
                self.bump();
                return Ok(());
            }
            if self.peek().is_none() {
                return self.error("unclosed array");
            }
            self.parse_value()?;
            self.skip_ws_and_newlines();
            match self.peek() {
                Some(',') => {
                    self.bump();
                }
                Some(']') => {
                    self.bump();
                    return Ok(());
                }
                _ => return self.error("expected ',' or ']' in array"),
            }
        }
    }

    fn parse_inline_table(&mut self) -> Result<(), String> {
        self.bump();
        let mut seen = HashSet::new();
        loop {
            self.skip_inline_ws();
            if self.peek() == Some('}') {
                self.bump();
                return Ok(());
            }
            if matches!(self.peek(), None | Some('\n') | Some('\r')) {
                return self.error("unclosed inline table");
            }
            let path = self.parse_key_path()?;
            self.skip_inline_ws();
            if self.peek() != Some('=') {
                return self.error("expected '=' in inline table");
            }
            self.bump();
            self.skip_inline_ws();
            self.parse_value()?;
            let key = path.join(".");
            if !seen.insert(key.clone()) {
                return self.error(format!("duplicate key '{key}' in inline table"));
            }
            self.skip_inline_ws();
            match self.peek() {
                Some(',') => {
                    self.bump();
                }
                Some('}') => {
                    self.bump();
                    return Ok(());
                }
                _ => return self.error("expected ',' or '}' in inline table"),
            }
        }
    }

    fn parse_scalar(&mut self) -> Result<(), String> {
        let start = self.pos;
        while self
            .peek()
            .is_some_and(|ch| !matches!(ch, ' ' | '\t' | '\n' | '\r' | ',' | ']' | '}' | '#'))
        {
            self.bump();
        }
        let raw: String = self.chars[start..self.pos].iter().collect();
        if raw.is_empty() {
            return self.error("expected value");
        }
        let valid = matches!(
            raw.as_str(),
            "true" | "false" | "inf" | "+inf" | "-inf" | "nan" | "+nan" | "-nan"
        ) || is_number(&raw)
            || is_datetime(&raw);
        if valid {
            Ok(())
        } else {
            self.error(format!("invalid value '{raw}'"))
        }
    }
}

fn is_bare_key_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_' || ch == '-'
}

fn is_number(raw: &str) -> bool {
    let lower = raw.to_ascii_lowercase();
    let signless = lower.strip_prefix(['+', '-']).unwrap_or(&lower);
    if let Some(value) = signless.strip_prefix("0x") {
        return !value.is_empty() && value.chars().all(|ch| ch.is_ascii_hexdigit() || ch == '_');
    }
    if let Some(value) = signless.strip_prefix("0o") {
        return !value.is_empty() && value.chars().all(|ch| matches!(ch, '0'..='7' | '_'));
    }
    if let Some(value) = signless.strip_prefix("0b") {
        return !value.is_empty() && value.chars().all(|ch| matches!(ch, '0' | '1' | '_'));
    }
    let (mantissa, exponent) = match signless.split_once('e') {
        Some((mantissa, exponent)) => (mantissa, Some(exponent)),
        None => (signless, None),
    };
    if mantissa.is_empty() {
        return false;
    }
    if let Some(exponent) = exponent {
        let exponent = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
        if exponent.is_empty() || !exponent.chars().all(|ch| ch.is_ascii_digit() || ch == '_') {
            return false;
        }
    }
    if !mantissa
        .chars()
        .all(|ch| ch.is_ascii_digit() || ch == '_' || ch == '.')
    {
        return false;
    }
    if mantissa.matches('.').count() > 1 || mantissa.starts_with('.') || mantissa.ends_with('.') {
        return false;
    }
    mantissa.chars().any(|ch| ch.is_ascii_digit())
}

fn is_datetime(raw: &str) -> bool {
    if raw.len() < 8 {
        return false;
    }
    let has_date = raw.chars().filter(|ch| *ch == '-').count() >= 2;
    let has_time = raw.contains(':');
    if !has_date && !has_time {
        return false;
    }
    raw.chars().all(|ch| {
        ch.is_ascii_digit() || matches!(ch, '-' | ':' | '.' | 'T' | 't' | 'Z' | 'z' | '+' | ' ')
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_toml() {
        let text = r#"
title = "dev"
count = 2
enabled = true
items = ["a", "b",]

[server]
host = "localhost"
port = 8080
"#;
        assert!(validate(text).is_empty(), "{:?}", validate(text));
    }

    #[test]
    fn rejects_duplicate_keys_and_malformed_lines() {
        assert_eq!(validate("a = 1\na = 2\n").len(), 1);
        assert_eq!(validate("[table]\nkey \"value\"\n").len(), 1);
        assert_eq!(validate("[a]\n[a]\n").len(), 1);
        assert_eq!(validate("value = @bad\n").len(), 1);
    }
}
