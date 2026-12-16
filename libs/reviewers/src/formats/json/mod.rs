// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Value {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

impl Value {
    pub(crate) fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Self::Object(entries) => entries
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    pub(crate) fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    pub(crate) fn as_array(&self) -> Option<&[Value]> {
        match self {
            Self::Array(values) => Some(values),
            _ => None,
        }
    }

    pub(crate) fn as_object(&self) -> Option<&[(String, Value)]> {
        match self {
            Self::Object(entries) => Some(entries),
            _ => None,
        }
    }

    pub(crate) fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(value) => Some(*value),
            _ => None,
        }
    }
}

pub(super) fn validate(text: &str) -> Vec<String> {
    match parse_value(text, false) {
        Ok(_) => Vec::new(),
        Err(err) => vec![format!("JSON: {err}")],
    }
}

pub(crate) fn parse_value(text: &str, json5: bool) -> Result<Value, String> {
    let mut parser = Parser::new(text, json5);
    parser.skip_ws()?;
    if parser.at_end() {
        return Err("unexpected end of input".to_string());
    }
    let value = parser.parse_value()?;
    parser.skip_ws()?;
    if !parser.at_end() {
        return Err(format!(
            "line {}: trailing characters after value",
            parser.line
        ));
    }
    Ok(value)
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    json5: bool,
}

impl Parser {
    fn new(text: &str, json5: bool) -> Self {
        Self {
            chars: text.chars().collect(),
            pos: 0,
            line: 1,
            json5,
        }
    }

    fn at_end(&self) -> bool {
        self.pos >= self.chars.len()
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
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

    fn skip_ws(&mut self) -> Result<(), String> {
        loop {
            while self.peek().is_some_and(char::is_whitespace) {
                self.bump();
            }
            if !self.json5 || self.peek() != Some('/') {
                return Ok(());
            }
            match self.chars.get(self.pos + 1).copied() {
                Some('/') => {
                    while self.peek().is_some() && self.peek() != Some('\n') {
                        self.bump();
                    }
                }
                Some('*') => {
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
                        return self.error("unclosed comment");
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    fn parse_value(&mut self) -> Result<Value, String> {
        self.skip_ws()?;
        let Some(ch) = self.peek() else {
            return self.error("unexpected end of input");
        };
        match ch {
            '{' => self.parse_object(),
            '[' => self.parse_array(),
            '"' => self.parse_string('"').map(Value::String),
            '\'' if self.json5 => self.parse_string('\'').map(Value::String),
            't' => self.parse_literal("true", Value::Bool(true)),
            'f' => self.parse_literal("false", Value::Bool(false)),
            'n' => self.parse_literal("null", Value::Null),
            '+' | '-' | '.' | '0'..='9' => self.parse_number(),
            _ if self.json5 && is_identifier_start(ch) => self.parse_json5_keyword(),
            _ => self.error(format!("unexpected character '{ch}'")),
        }
    }

    fn parse_literal(&mut self, literal: &str, value: Value) -> Result<Value, String> {
        let start = self.pos;
        for expected in literal.chars() {
            if self.bump() != Some(expected) {
                self.pos = start;
                return self.error(format!("expected '{literal}'"));
            }
        }
        Ok(value)
    }

    fn parse_json5_keyword(&mut self) -> Result<Value, String> {
        let start = self.pos;
        while self
            .peek()
            .is_some_and(|ch| ch.is_alphanumeric() || ch == '_' || ch == '$')
        {
            self.bump();
        }
        let word: String = self.chars[start..self.pos].iter().collect();
        match word.as_str() {
            "Infinity" => Ok(Value::Number(f64::INFINITY)),
            "NaN" => Ok(Value::Number(f64::NAN)),
            other => {
                self.pos = start;
                self.error(format!("unexpected identifier '{other}'"))
            }
        }
    }

    fn parse_object(&mut self) -> Result<Value, String> {
        self.bump();
        let mut entries: Vec<(String, Value)> = Vec::new();
        let mut keys = HashSet::new();
        self.skip_ws()?;
        if self.peek() == Some('}') {
            self.bump();
            return Ok(Value::Object(entries));
        }
        loop {
            self.skip_ws()?;
            if self.json5 && self.peek() == Some('}') {
                self.bump();
                return Ok(Value::Object(entries));
            }
            let key_line = self.line;
            let key = match self.peek() {
                Some('"') => self.parse_string('"')?,
                Some('\'') if self.json5 => self.parse_string('\'')?,
                Some(ch) if self.json5 && is_identifier_start(ch) => self.parse_unquoted_key()?,
                _ => return self.error("expected object key"),
            };
            if !keys.insert(key.clone()) {
                return Err(format!("line {key_line}: duplicate key '{key}'"));
            }
            self.skip_ws()?;
            if self.bump() != Some(':') {
                return self.error("expected ':' after object key");
            }
            let value = self.parse_value()?;
            entries.push((key, value));
            self.skip_ws()?;
            match self.peek() {
                Some(',') => {
                    self.bump();
                    self.skip_ws()?;
                    if self.peek() == Some('}') && self.json5 {
                        self.bump();
                        return Ok(Value::Object(entries));
                    }
                }
                Some('}') => {
                    self.bump();
                    return Ok(Value::Object(entries));
                }
                _ => return self.error("expected ',' or '}' in object"),
            }
        }
    }

    fn parse_unquoted_key(&mut self) -> Result<String, String> {
        let start = self.pos;
        while self
            .peek()
            .is_some_and(|ch| ch.is_alphanumeric() || matches!(ch, '_' | '$' | '-'))
        {
            self.bump();
        }
        Ok(self.chars[start..self.pos].iter().collect())
    }

    fn parse_array(&mut self) -> Result<Value, String> {
        self.bump();
        let mut values = Vec::new();
        self.skip_ws()?;
        if self.peek() == Some(']') {
            self.bump();
            return Ok(Value::Array(values));
        }
        loop {
            self.skip_ws()?;
            if self.json5 && self.peek() == Some(']') {
                self.bump();
                return Ok(Value::Array(values));
            }
            values.push(self.parse_value()?);
            self.skip_ws()?;
            match self.peek() {
                Some(',') => {
                    self.bump();
                    self.skip_ws()?;
                    if self.peek() == Some(']') && self.json5 {
                        self.bump();
                        return Ok(Value::Array(values));
                    }
                }
                Some(']') => {
                    self.bump();
                    return Ok(Value::Array(values));
                }
                _ => return self.error("expected ',' or ']' in array"),
            }
        }
    }

    fn parse_string(&mut self, quote: char) -> Result<String, String> {
        let start_line = self.line;
        self.bump();
        let mut output = String::new();
        loop {
            let Some(ch) = self.bump() else {
                return Err(format!("line {start_line}: unclosed string"));
            };
            if ch == quote {
                return Ok(output);
            }
            if ch == '\\' {
                let Some(escape) = self.bump() else {
                    return Err(format!("line {start_line}: unclosed string"));
                };
                match escape {
                    '"' => output.push('"'),
                    '\'' if self.json5 => output.push('\''),
                    '\\' => output.push('\\'),
                    '/' => output.push('/'),
                    'b' => output.push('\u{0008}'),
                    'f' => output.push('\u{000c}'),
                    'n' => output.push('\n'),
                    'r' => output.push('\r'),
                    't' => output.push('\t'),
                    'u' => {
                        let mut code = 0u32;
                        for _ in 0..4 {
                            let Some(hex) = self.bump() else {
                                return self.error("incomplete \\u escape");
                            };
                            let digit = hex
                                .to_digit(16)
                                .ok_or_else(|| "invalid \\u escape".to_string())?;
                            code = code * 16 + digit;
                        }
                        if let Some(decoded) = char::from_u32(code) {
                            output.push(decoded);
                        } else if !self.json5 {
                            return self.error("invalid unicode escape");
                        }
                    }
                    '\n' if self.json5 => self.line -= 1,
                    '\r' if self.json5 => {
                        if self.peek() == Some('\n') {
                            self.bump();
                        }
                    }
                    other => {
                        if self.json5 {
                            output.push(other);
                        } else {
                            return self.error(format!("invalid escape '\\{other}'"));
                        }
                    }
                }
                continue;
            }
            if ch == '\n' && !self.json5 {
                return Err(format!("line {start_line}: unclosed string"));
            }
            if (ch as u32) < 0x20 && !self.json5 {
                return self.error("control character in string");
            }
            output.push(ch);
        }
    }

    fn parse_number(&mut self) -> Result<Value, String> {
        let start = self.pos;
        let start_line = self.line;
        if self.json5 && self.peek() == Some('+') {
            self.bump();
        }
        if self.peek() == Some('-') {
            self.bump();
        }
        if self.json5 {
            let rest: String = self.chars[self.pos..]
                .iter()
                .take(8)
                .collect::<String>()
                .to_ascii_lowercase();
            if rest.starts_with("infinity") {
                for _ in 0..8 {
                    self.bump();
                }
                return Ok(Value::Number(f64::INFINITY));
            }
            if rest.starts_with("nan") {
                for _ in 0..3 {
                    self.bump();
                }
                return Ok(Value::Number(f64::NAN));
            }
            if rest.starts_with("0x") {
                self.bump();
                self.bump();
                let digits_start = self.pos;
                while self.peek().is_some_and(|ch| ch.is_ascii_hexdigit()) {
                    self.bump();
                }
                if self.pos == digits_start {
                    return Err(format!("line {start_line}: invalid hex number"));
                }
                return Ok(Value::Number(0.0));
            }
        }
        let mut integer_digits = 0;
        while self.peek().is_some_and(|ch| ch.is_ascii_digit()) {
            self.bump();
            integer_digits += 1;
        }
        if integer_digits == 0 && self.peek() != Some('.') {
            return Err(format!("line {start_line}: invalid number"));
        }
        if !self.json5 && integer_digits > 1 && self.chars[start] == '0' {
            return Err(format!("line {start_line}: leading zero in number"));
        }
        if self.peek() == Some('.') {
            self.bump();
            let mut fraction = 0;
            while self.peek().is_some_and(|ch| ch.is_ascii_digit()) {
                self.bump();
                fraction += 1;
            }
            if fraction == 0 && !self.json5 {
                return Err(format!("line {start_line}: invalid number"));
            }
        }
        if matches!(self.peek(), Some('e') | Some('E')) {
            self.bump();
            if matches!(self.peek(), Some('+') | Some('-')) {
                self.bump();
            }
            let mut exponent = 0;
            while self.peek().is_some_and(|ch| ch.is_ascii_digit()) {
                self.bump();
                exponent += 1;
            }
            if exponent == 0 {
                return Err(format!("line {start_line}: invalid exponent"));
            }
        }
        let raw: String = self.chars[start..self.pos].iter().collect();
        raw.parse::<f64>()
            .map(Value::Number)
            .map_err(|_| format!("line {start_line}: invalid number"))
    }
}

fn is_identifier_start(ch: char) -> bool {
    ch.is_alphabetic() || ch == '_' || ch == '$'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_json() {
        assert!(validate("{\"a\":1}").is_empty());
        assert_eq!(validate("{").len(), 1);
    }

    #[test]
    fn rejects_duplicate_keys_and_trailing_data() {
        assert_eq!(validate("{\"a\":1,\"a\":2}").len(), 1);
        assert_eq!(validate("{} {}").len(), 1);
        assert_eq!(validate("{\"a\": [1, 2,]}").len(), 1);
    }

    #[test]
    fn parses_values() {
        let value = parse_value("{\"name\":\"dev\",\"items\":[1,true,null]}", false).unwrap();
        assert_eq!(value.get("name").and_then(Value::as_str), Some("dev"));
    }
}
