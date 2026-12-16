// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashSet;

#[derive(Debug, Clone)]
pub(crate) struct Tag {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub line: usize,
}

pub(super) fn validate(text: &str) -> Vec<String> {
    match scan_tags(text) {
        Ok(_) => Vec::new(),
        Err(err) => vec![format!("XML: {err}")],
    }
}

pub(crate) fn scan_tags(text: &str) -> Result<Vec<Tag>, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut parser = Parser::new(text);
    parser.parse()
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    stack: Vec<String>,
    tags: Vec<Tag>,
    root_seen: bool,
    root_closed: bool,
}

impl Parser {
    fn new(text: &str) -> Self {
        Self {
            chars: text.chars().collect(),
            pos: 0,
            line: 1,
            stack: Vec::new(),
            tags: Vec::new(),
            root_seen: false,
            root_closed: false,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<char> {
        self.chars.get(self.pos + offset).copied()
    }

    fn starts_with(&self, pattern: &str) -> bool {
        pattern
            .chars()
            .enumerate()
            .all(|(offset, ch)| self.peek_at(offset) == Some(ch))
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

    fn skip_ws(&mut self) -> bool {
        let start = self.pos;
        while self.peek().is_some_and(char::is_whitespace) {
            self.bump();
        }
        self.pos > start
    }

    fn parse(&mut self) -> Result<Vec<Tag>, String> {
        while let Some(ch) = self.peek() {
            if ch == '<' {
                self.parse_markup()?;
            } else {
                self.parse_text()?;
            }
        }
        if let Some(open) = self.stack.last() {
            return self.error(format!("unclosed element '<{open}>'"));
        }
        if !self.root_seen {
            return self.error("no root element");
        }
        Ok(std::mem::take(&mut self.tags))
    }

    fn parse_text(&mut self) -> Result<(), String> {
        let start_line = self.line;
        let mut text = String::new();
        while let Some(ch) = self.peek() {
            if ch == '<' {
                break;
            }
            if ch == '&' {
                self.parse_entity(start_line)?;
                text.push_str("&entity;");
                continue;
            }
            text.push(ch);
            self.bump();
        }
        if self.stack.is_empty() && !text.trim().is_empty() {
            if self.root_closed || self.root_seen {
                return Err(format!("line {start_line}: text outside root element"));
            }
            return Err(format!("line {start_line}: text before root element"));
        }
        Ok(())
    }

    fn parse_entity(&mut self, line: usize) -> Result<(), String> {
        self.bump();
        let mut name = String::new();
        while let Some(ch) = self.peek() {
            if ch == ';' {
                self.bump();
                if name.is_empty() {
                    return Err(format!("line {line}: empty entity reference"));
                }
                if let Some(number) = name.strip_prefix('#') {
                    let digits = number.strip_prefix(['x', 'X']).unwrap_or(number);
                    if digits.is_empty() {
                        return Err(format!("line {line}: invalid character reference"));
                    }
                    let valid = if number.starts_with(['x', 'X']) {
                        digits.chars().all(|ch| ch.is_ascii_hexdigit())
                    } else {
                        digits.chars().all(|ch| ch.is_ascii_digit())
                    };
                    if !valid {
                        return Err(format!("line {line}: invalid character reference"));
                    }
                } else if !is_name_start(name.chars().next().unwrap())
                    || !name.chars().all(is_name_char)
                {
                    return Err(format!("line {line}: invalid entity reference '&{name};'"));
                }
                return Ok(());
            }
            if ch.is_whitespace() || ch == '<' || ch == '&' {
                return Err(format!("line {line}: unterminated entity reference"));
            }
            name.push(ch);
            self.bump();
        }
        Err(format!("line {line}: unterminated entity reference"))
    }

    fn parse_markup(&mut self) -> Result<(), String> {
        if self.starts_with("<!--") {
            return self.parse_comment();
        }
        if self.starts_with("<![CDATA[") {
            return self.parse_cdata();
        }
        if self.starts_with("<?") {
            return self.parse_pi();
        }
        if self.starts_with("<!DOCTYPE") {
            return self.parse_doctype();
        }
        if self.starts_with("<!") {
            return self.error("unsupported markup declaration");
        }
        if self.starts_with("</") {
            return self.parse_close_tag();
        }
        self.parse_start_tag()
    }

    fn parse_comment(&mut self) -> Result<(), String> {
        let start_line = self.line;
        for _ in 0..4 {
            self.bump();
        }
        loop {
            if self.peek().is_none() {
                return Err(format!("line {start_line}: unclosed comment"));
            }
            if self.starts_with("-->") {
                for _ in 0..3 {
                    self.bump();
                }
                return Ok(());
            }
            if self.starts_with("--") {
                return self.error("'--' is not allowed inside a comment");
            }
            self.bump();
        }
    }

    fn parse_cdata(&mut self) -> Result<(), String> {
        let start_line = self.line;
        if self.stack.is_empty() {
            return self.error("CDATA section outside root element");
        }
        for _ in 0..9 {
            self.bump();
        }
        loop {
            if self.peek().is_none() {
                return Err(format!("line {start_line}: unclosed CDATA section"));
            }
            if self.starts_with("]]>") {
                for _ in 0..3 {
                    self.bump();
                }
                return Ok(());
            }
            self.bump();
        }
    }

    fn parse_pi(&mut self) -> Result<(), String> {
        let start_line = self.line;
        self.bump();
        self.bump();
        let target = self.parse_name()?;
        if target.eq_ignore_ascii_case("xml") && self.pos > 5 {
            return Err(format!("line {start_line}: XML declaration must be first"));
        }
        loop {
            if self.peek().is_none() {
                return Err(format!(
                    "line {start_line}: unclosed processing instruction"
                ));
            }
            if self.starts_with("?>") {
                self.bump();
                self.bump();
                return Ok(());
            }
            self.bump();
        }
    }

    fn parse_doctype(&mut self) -> Result<(), String> {
        let start_line = self.line;
        if self.root_seen {
            return self.error("DOCTYPE after root element");
        }
        for _ in 0..9 {
            self.bump();
        }
        let mut bracket_depth = 0usize;
        let mut quote: Option<char> = None;
        loop {
            let Some(ch) = self.bump() else {
                return Err(format!("line {start_line}: unclosed DOCTYPE"));
            };
            if let Some(active) = quote {
                if ch == active {
                    quote = None;
                }
                continue;
            }
            match ch {
                '"' | '\'' => quote = Some(ch),
                '[' => bracket_depth += 1,
                ']' => bracket_depth = bracket_depth.saturating_sub(1),
                '>' if bracket_depth == 0 => return Ok(()),
                _ => {}
            }
        }
    }

    fn parse_close_tag(&mut self) -> Result<(), String> {
        self.bump();
        self.bump();
        let name = self.parse_name()?;
        self.skip_ws();
        if self.peek() != Some('>') {
            return self.error(format!("expected '>' in closing tag '</{name}>'"));
        }
        self.bump();
        let Some(open) = self.stack.pop() else {
            return self.error(format!("unexpected closing tag '</{name}>'"));
        };
        if open != name {
            return self.error(format!("mismatched closing tag '</{name}>' for '<{open}>'"));
        }
        if self.stack.is_empty() {
            self.root_closed = true;
        }
        Ok(())
    }

    fn parse_start_tag(&mut self) -> Result<(), String> {
        let line = self.line;
        self.bump();
        if self.root_seen && self.stack.is_empty() {
            return self.error("multiple root elements");
        }
        let name = self.parse_name()?;
        let mut attrs = Vec::new();
        let mut seen = HashSet::new();
        let mut need_ws = true;
        loop {
            let skipped = self.skip_ws();
            if self.peek() == Some('>') {
                self.bump();
                self.tags.push(Tag {
                    name: name.clone(),
                    attrs,
                    line,
                });
                if self.stack.is_empty() {
                    self.root_seen = true;
                }
                self.stack.push(name);
                return Ok(());
            }
            if self.starts_with("/>") {
                self.bump();
                self.bump();
                self.tags.push(Tag { name, attrs, line });
                if self.stack.is_empty() {
                    self.root_seen = true;
                    self.root_closed = true;
                }
                return Ok(());
            }
            if self.peek().is_none() {
                return self.error("unclosed start tag");
            }
            if need_ws && !skipped {
                return self.error("expected whitespace before attribute");
            }
            let attr_name = self.parse_name()?;
            if !seen.insert(attr_name.clone()) {
                return self.error(format!("duplicate attribute '{attr_name}'"));
            }
            self.skip_ws();
            if self.peek() != Some('=') {
                return self.error(format!("expected '=' after attribute '{attr_name}'"));
            }
            self.bump();
            self.skip_ws();
            let quote = match self.peek() {
                Some(ch @ ('"' | '\'')) => {
                    self.bump();
                    ch
                }
                _ => return self.error("expected quoted attribute value"),
            };
            let mut value = String::new();
            loop {
                let Some(ch) = self.bump() else {
                    return self.error("unclosed attribute value");
                };
                if ch == quote {
                    break;
                }
                if ch == '<' {
                    return self.error("'<' is not allowed in attribute values");
                }
                if ch == '&' {
                    self.pos -= 1;
                    self.parse_entity(self.line)?;
                    value.push_str("&entity;");
                    continue;
                }
                value.push(ch);
            }
            attrs.push((attr_name, value));
            need_ws = true;
        }
    }

    fn parse_name(&mut self) -> Result<String, String> {
        let Some(first) = self.peek() else {
            return self.error("expected name");
        };
        if !is_name_start(first) {
            return self.error(format!("invalid name start '{first}'"));
        }
        let mut name = String::new();
        name.push(self.bump().unwrap());
        while let Some(ch) = self.peek() {
            if !is_name_char(ch) {
                break;
            }
            name.push(self.bump().unwrap());
        }
        Ok(name)
    }
}

fn is_name_start(ch: char) -> bool {
    ch.is_alphabetic() || ch == '_' || ch == ':'
}

fn is_name_char(ch: char) -> bool {
    ch.is_alphanumeric() || matches!(ch, '_' | ':' | '-' | '.')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_xml() {
        assert!(validate("<root><child id=\"a\">text &amp; more</child></root>").is_empty());
        assert!(validate("<?xml version=\"1.0\"?>\n<a/>").is_empty());
    }

    #[test]
    fn rejects_malformed_xml() {
        assert_eq!(validate("<root><child></root>").len(), 1);
        assert_eq!(validate("<root a=\"1\" a=\"2\"/>").len(), 1);
        assert_eq!(validate("<root>&broken</root>").len(), 1);
        assert_eq!(validate("<root/>text").len(), 1);
    }
}
