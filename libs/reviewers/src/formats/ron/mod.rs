// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashSet;

pub(super) fn validate(text: &str) -> Vec<String> {
    let mut parser = Parser::new(text);
    match parser.parse_document() {
        Ok(()) => Vec::new(),
        Err(err) => vec![format!("RON: {err}")],
    }
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
    line: usize,
}

impl Parser {
    fn new(text: &str) -> Self {
        Self {
            chars: text.chars().collect(),
            pos: 0,
            line: 1,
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

    fn skip_ws(&mut self) -> Result<(), String> {
        loop {
            while self.peek().is_some_and(char::is_whitespace) {
                self.bump();
            }
            if self.peek() == Some('/') && self.peek_at(1) == Some('/') {
                while self.peek().is_some_and(|ch| ch != '\n') {
                    self.bump();
                }
                continue;
            }
            if self.peek() == Some('/') && self.peek_at(1) == Some('*') {
                let start_line = self.line;
                self.bump();
                self.bump();
                let mut depth = 1usize;
                while depth > 0 {
                    let Some(ch) = self.bump() else {
                        return Err(format!("line {start_line}: unclosed comment"));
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
            return Ok(());
        }
    }

    fn parse_document(&mut self) -> Result<(), String> {
        self.skip_ws()?;
        if self.peek().is_none() {
            return Ok(());
        }
        self.parse_value()?;
        self.skip_ws()?;
        if self.peek().is_some() {
            return self.error("trailing characters after value");
        }
        Ok(())
    }

    fn parse_value(&mut self) -> Result<(), String> {
        self.skip_ws()?;
        let Some(ch) = self.peek() else {
            return self.error("expected value");
        };
        match ch {
            '(' => self.parse_parens(false),
            '[' => self.parse_list(),
            '{' => self.parse_map(),
            '"' => self.parse_string(),
            '\'' => self.parse_char(),
            '#' if self.peek_at(1) == Some('!') => {
                self.skip_attribute()?;
                self.parse_value()
            }
            '#' => {
                self.skip_attribute()?;
                self.parse_value()
            }
            _ => self.parse_atom(),
        }
    }

    fn skip_attribute(&mut self) -> Result<(), String> {
        while self.peek() == Some('#') {
            self.bump();
            if self.peek() == Some('!') {
                self.bump();
            }
            if self.peek() == Some('[') {
                self.skip_balanced('[', ']')?;
            } else {
                return self.error("expected '[' after '#'");
            }
            self.skip_ws()?;
        }
        Ok(())
    }

    fn skip_balanced(&mut self, open: char, close: char) -> Result<(), String> {
        let start_line = self.line;
        self.bump();
        let mut depth = 1usize;
        while depth > 0 {
            let Some(ch) = self.bump() else {
                return Err(format!("line {start_line}: unclosed '{open}'"));
            };
            match ch {
                '"' | '\'' => {
                    self.pos -= 1;
                    if ch == '"' {
                        self.parse_string()?;
                    } else {
                        self.parse_char()?;
                    }
                }
                '/' if self.peek() == Some('/') => {
                    while self.peek().is_some_and(|ch| ch != '\n') {
                        self.bump();
                    }
                }
                c if c == open => depth += 1,
                c if c == close => depth -= 1,
                _ => {}
            }
        }
        Ok(())
    }

    fn parse_atom(&mut self) -> Result<(), String> {
        let start = self.pos;
        let first = self.bump().unwrap();
        if first.is_ascii_digit() || first == '-' || first == '+' {
            while self
                .peek()
                .is_some_and(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '+' | '-'))
            {
                self.bump();
            }
            return Ok(());
        }
        if !(first.is_alphabetic() || first == '_') {
            return Err(format!(
                "line {}: unexpected character '{first}'",
                self.line
            ));
        }
        while self
            .peek()
            .is_some_and(|ch| ch.is_alphanumeric() || matches!(ch, '_' | ':' | '.'))
        {
            self.bump();
        }
        let word: String = self.chars[start..self.pos].iter().collect();
        if word.contains('/') {
            return self.error("invalid atom");
        }
        self.skip_ws()?;
        if self.peek() == Some('(') {
            self.parse_parens(true)?;
        } else if self.peek() == Some('{') {
            self.parse_map()?;
        }
        Ok(())
    }

    fn parse_parens(&mut self, named: bool) -> Result<(), String> {
        let start_line = self.line;
        self.bump();
        self.skip_ws()?;
        if self.peek() == Some(')') {
            self.bump();
            return Ok(());
        }
        loop {
            self.skip_ws()?;
            if self.peek() == Some(')') {
                self.bump();
                return Ok(());
            }
            if self.peek().is_none() {
                return Err(format!("line {start_line}: unclosed '('"));
            }
            self.parse_field_or_value(named)?;
            self.skip_ws()?;
            match self.peek() {
                Some(',') => {
                    self.bump();
                }
                Some(')') => {
                    self.bump();
                    return Ok(());
                }
                _ => return self.error("expected ',' or ')'"),
            }
        }
    }

    fn parse_field_or_value(&mut self, named: bool) -> Result<(), String> {
        let save = (self.pos, self.line);
        if self
            .peek()
            .is_some_and(|ch| ch.is_alphabetic() || ch == '_')
        {
            let start = self.pos;
            while self
                .peek()
                .is_some_and(|ch| ch.is_alphanumeric() || ch == '_')
            {
                self.bump();
            }
            self.skip_ws()?;
            if self.peek() == Some(':') {
                self.bump();
                return self.parse_value();
            }
            self.pos = start;
            self.line = save.1;
        }
        if named && self.peek() == Some(':') {
            return self.error("field name missing");
        }
        self.parse_value()
    }

    fn parse_list(&mut self) -> Result<(), String> {
        let start_line = self.line;
        self.bump();
        self.skip_ws()?;
        if self.peek() == Some(']') {
            self.bump();
            return Ok(());
        }
        loop {
            self.skip_ws()?;
            if self.peek() == Some(']') {
                self.bump();
                return Ok(());
            }
            if self.peek().is_none() {
                return Err(format!("line {start_line}: unclosed '['"));
            }
            self.parse_value()?;
            self.skip_ws()?;
            match self.peek() {
                Some(',') => {
                    self.bump();
                }
                Some(']') => {
                    self.bump();
                    return Ok(());
                }
                _ => return self.error("expected ',' or ']'"),
            }
        }
    }

    fn parse_map(&mut self) -> Result<(), String> {
        let start_line = self.line;
        self.bump();
        self.skip_ws()?;
        if self.peek() == Some('}') {
            self.bump();
            return Ok(());
        }
        let mut seen = HashSet::new();
        loop {
            self.skip_ws()?;
            if self.peek() == Some('}') {
                self.bump();
                return Ok(());
            }
            if self.peek().is_none() {
                return Err(format!("line {start_line}: unclosed '{{'"));
            }
            let key_start = self.pos;
            self.parse_value()?;
            let key: String = self.chars[key_start..self.pos].iter().collect();
            self.skip_ws()?;
            if self.peek() != Some(':') {
                return self.error("expected ':' after map key");
            }
            self.bump();
            if matches!(key.trim(), s if s.starts_with('"') || s.starts_with('\''))
                && !seen.insert(key.clone())
            {
                return self.error(format!("duplicate map key {}", key.trim()));
            }
            self.parse_value()?;
            self.skip_ws()?;
            match self.peek() {
                Some(',') => {
                    self.bump();
                }
                Some('}') => {
                    self.bump();
                    return Ok(());
                }
                _ => return self.error("expected ',' or '}'"),
            }
        }
    }

    fn parse_string(&mut self) -> Result<(), String> {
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

    fn parse_char(&mut self) -> Result<(), String> {
        let start_line = self.line;
        self.bump();
        let Some(first) = self.bump() else {
            return Err(format!("line {start_line}: unclosed char literal"));
        };
        if first == '\\' {
            let Some(escape) = self.bump() else {
                return Err(format!("line {start_line}: incomplete char escape"));
            };
            if escape == 'u' && self.peek() == Some('{') {
                while let Some(ch) = self.bump() {
                    if ch == '}' {
                        break;
                    }
                }
            }
        } else if first == '\'' {
            return self.error("empty char literal");
        }
        if self.peek() != Some('\'') {
            return self.error("char literal must contain one character");
        }
        self.bump();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_ron() {
        assert!(validate("Config(name: \"dev\", debug: true)").is_empty());
        assert!(validate("[1, 2, 3]").is_empty());
        assert_eq!(validate("Config(name: \"dev\"").len(), 1);
        assert_eq!(validate("{ \"a\": 1, \"a\": 2 }").len(), 1);
        assert_eq!(validate("Config(name: 'ab')").len(), 1);
    }
}
