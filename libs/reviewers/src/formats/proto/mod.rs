// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashSet;

pub(super) fn validate(text: &str) -> Vec<String> {
    match validate_proto(text) {
        Ok(()) => Vec::new(),
        Err(err) => vec![format!("protobuf: {err}")],
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Ident(String),
    Str(String),
    Number(String),
    Punct(char),
}

fn validate_proto(text: &str) -> Result<(), String> {
    let tokens = lex(text)?;
    let mut parser = Parser {
        tokens,
        pos: 0,
        proto3: false,
        syntax_seen: false,
        type_scopes: vec![HashSet::new()],
    };
    parser.parse_file()
}

fn lex(text: &str) -> Result<Vec<(Token, usize)>, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut pos = 0usize;
    let mut line = 1usize;
    let mut tokens = Vec::new();
    while pos < chars.len() {
        let ch = chars[pos];
        match ch {
            '\n' => {
                line += 1;
                pos += 1;
            }
            c if c.is_whitespace() || c == '\u{feff}' => pos += 1,
            '/' if chars.get(pos + 1) == Some(&'/') => {
                while pos < chars.len() && chars[pos] != '\n' {
                    pos += 1;
                }
            }
            '/' if chars.get(pos + 1) == Some(&'*') => {
                let start_line = line;
                pos += 2;
                let mut closed = false;
                while pos + 1 < chars.len() {
                    if chars[pos] == '*' && chars[pos + 1] == '/' {
                        pos += 2;
                        closed = true;
                        break;
                    }
                    if chars[pos] == '\n' {
                        line += 1;
                    }
                    pos += 1;
                }
                if !closed {
                    return Err(format!("line {start_line}: unclosed block comment"));
                }
            }
            '"' | '\'' => {
                let quote = ch;
                let start_line = line;
                pos += 1;
                let mut value = String::new();
                let mut closed = false;
                while pos < chars.len() {
                    let current = chars[pos];
                    if current == '\\' {
                        pos += 1;
                        if pos < chars.len() {
                            value.push(chars[pos]);
                            pos += 1;
                        }
                        continue;
                    }
                    if current == quote {
                        pos += 1;
                        closed = true;
                        break;
                    }
                    if current == '\n' {
                        return Err(format!("line {start_line}: unclosed string"));
                    }
                    value.push(current);
                    pos += 1;
                }
                if !closed {
                    return Err(format!("line {start_line}: unclosed string"));
                }
                tokens.push((Token::Str(value), start_line));
            }
            c if c.is_ascii_digit() => {
                let start = pos;
                pos += 1;
                while pos < chars.len() && chars[pos].is_ascii_digit() {
                    pos += 1;
                }
                let value: String = chars[start..pos].iter().collect();
                tokens.push((Token::Number(value), line));
            }
            c if c.is_alphabetic() || c == '_' => {
                let start = pos;
                pos += 1;
                while pos < chars.len() && (chars[pos].is_alphanumeric() || chars[pos] == '_') {
                    pos += 1;
                }
                let value: String = chars[start..pos].iter().collect();
                tokens.push((Token::Ident(value), line));
            }
            other => {
                tokens.push((Token::Punct(other), line));
                pos += 1;
            }
        }
    }
    Ok(tokens)
}

struct Parser {
    tokens: Vec<(Token, usize)>,
    pos: usize,
    proto3: bool,
    syntax_seen: bool,
    type_scopes: Vec<HashSet<String>>,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos).map(|(token, _)| token)
    }

    fn peek_line(&self) -> usize {
        self.tokens
            .get(self.pos)
            .map(|(_, line)| *line)
            .unwrap_or(1)
    }

    fn bump(&mut self) -> Option<(Token, usize)> {
        let entry = self.tokens.get(self.pos).cloned();
        if entry.is_some() {
            self.pos += 1;
        }
        entry
    }

    fn error<T>(&self, message: impl Into<String>) -> Result<T, String> {
        Err(format!("line {}: {}", self.peek_line(), message.into()))
    }

    fn expect_punct(&mut self, expected: char) -> Result<(), String> {
        match self.bump() {
            Some((Token::Punct(ch), _)) if ch == expected => Ok(()),
            Some((other, line)) => Err(format!(
                "line {line}: expected '{expected}', found {other:?}"
            )),
            None => self.error(format!("expected '{expected}', found end of input")),
        }
    }

    fn expect_ident(&mut self) -> Result<String, String> {
        match self.bump() {
            Some((Token::Ident(name), _)) => Ok(name),
            Some((other, line)) => {
                Err(format!("line {line}: expected identifier, found {other:?}"))
            }
            None => self.error("expected identifier, found end of input"),
        }
    }

    fn expect_str(&mut self) -> Result<String, String> {
        match self.bump() {
            Some((Token::Str(value), _)) => Ok(value),
            Some((other, line)) => Err(format!("line {line}: expected string, found {other:?}")),
            None => self.error("expected string, found end of input"),
        }
    }

    fn expect_keyword(&mut self, keyword: &str) -> Result<(), String> {
        let line = self.peek_line();
        let value = self.expect_ident()?;
        if value != keyword {
            return Err(format!(
                "line {line}: expected '{keyword}', found '{value}'"
            ));
        }
        Ok(())
    }

    fn register_type(&mut self, name: &str) -> Result<(), String> {
        let line = self.peek_line();
        let Some(scope) = self.type_scopes.last_mut() else {
            return self.error("missing type scope");
        };
        if !scope.insert(name.to_string()) {
            return Err(format!("line {line}: duplicate type '{name}'"));
        }
        Ok(())
    }

    fn parse_file(&mut self) -> Result<(), String> {
        while self.peek().is_some() {
            let line = self.peek_line();
            let keyword = self.expect_ident()?;
            match keyword.as_str() {
                "syntax" => {
                    if self.syntax_seen {
                        return Err(format!("line {line}: duplicate syntax declaration"));
                    }
                    self.syntax_seen = true;
                    self.expect_punct('=')?;
                    let value = self.expect_str()?;
                    if !matches!(value.as_str(), "proto2" | "proto3") {
                        return Err(format!("line {line}: unsupported syntax '{value}'"));
                    }
                    self.proto3 = value == "proto3";
                    self.expect_punct(';')?;
                }
                "edition" => {
                    self.expect_punct('=')?;
                    let _ = self.expect_str()?;
                    self.expect_punct(';')?;
                }
                "package" => {
                    self.parse_dotted_name()?;
                    self.expect_punct(';')?;
                }
                "import" => {
                    if let Some(Token::Ident(word)) = self.peek()
                        && matches!(word.as_str(), "public" | "weak")
                    {
                        self.bump();
                    }
                    let _ = self.expect_str()?;
                    self.expect_punct(';')?;
                }
                "option" => self.skip_statement()?,
                "message" => self.parse_message()?,
                "enum" => self.parse_enum()?,
                "service" => self.parse_service()?,
                "extend" => self.parse_extend()?,
                _ => {
                    return Err(format!(
                        "line {line}: unexpected top-level declaration '{keyword}'"
                    ));
                }
            }
        }
        Ok(())
    }

    fn parse_dotted_name(&mut self) -> Result<(), String> {
        if self.peek() == Some(&Token::Punct('.')) {
            self.bump();
        }
        self.expect_ident()?;
        while self.peek() == Some(&Token::Punct('.')) {
            self.bump();
            self.expect_ident()?;
        }
        Ok(())
    }

    fn parse_type_ref(&mut self) -> Result<(), String> {
        if self.peek() == Some(&Token::Punct('.')) {
            self.bump();
        }
        self.expect_ident()?;
        while self.peek() == Some(&Token::Punct('.')) {
            self.bump();
            self.expect_ident()?;
        }
        Ok(())
    }

    fn parse_message(&mut self) -> Result<(), String> {
        let line = self.peek_line();
        let name = self.expect_ident()?;
        self.register_type(&name)?;
        self.expect_punct('{')?;
        self.type_scopes.push(HashSet::new());
        let mut fields = HashSet::new();
        let mut numbers = HashSet::new();
        while self.peek() != Some(&Token::Punct('}')) {
            if self.peek().is_none() {
                return Err(format!("line {line}: unclosed message '{name}'"));
            }
            if let Some(Token::Ident(keyword)) = self.peek().cloned() {
                match keyword.as_str() {
                    "message" => {
                        self.bump();
                        self.parse_message()?;
                        continue;
                    }
                    "enum" => {
                        self.bump();
                        self.parse_enum()?;
                        continue;
                    }
                    "option" | "reserved" | "extensions" => {
                        self.bump();
                        self.skip_statement()?;
                        continue;
                    }
                    "oneof" => {
                        self.bump();
                        self.parse_oneof(&mut fields, &mut numbers)?;
                        continue;
                    }
                    _ => {}
                }
            }
            self.parse_field(&mut fields, &mut numbers)?;
        }
        self.expect_punct('}')?;
        self.type_scopes.pop();
        Ok(())
    }

    fn parse_oneof(
        &mut self,
        fields: &mut HashSet<String>,
        numbers: &mut HashSet<u64>,
    ) -> Result<(), String> {
        let line = self.peek_line();
        let name = self.expect_ident()?;
        if !fields.insert(name.clone()) {
            return Err(format!("line {line}: duplicate field or oneof '{name}'"));
        }
        self.expect_punct('{')?;
        while self.peek() != Some(&Token::Punct('}')) {
            if self.peek().is_none() {
                return Err(format!("line {line}: unclosed oneof '{name}'"));
            }
            if let Some(Token::Ident(keyword)) = self.peek()
                && keyword == "option"
            {
                self.bump();
                self.skip_statement()?;
                continue;
            }
            self.parse_field(fields, numbers)?;
        }
        self.expect_punct('}')
    }

    fn parse_field(
        &mut self,
        fields: &mut HashSet<String>,
        numbers: &mut HashSet<u64>,
    ) -> Result<(), String> {
        let line = self.peek_line();
        if let Some(Token::Ident(label)) = self.peek()
            && matches!(label.as_str(), "optional" | "repeated" | "required")
        {
            if self.proto3 && label == "required" {
                return self.error("'required' is not allowed in proto3");
            }
            self.bump();
        }
        if let Some(Token::Ident(word)) = self.peek()
            && word == "map"
        {
            self.bump();
            self.expect_punct('<')?;
            self.parse_type_ref()?;
            self.expect_punct(',')?;
            self.parse_type_ref()?;
            self.expect_punct('>')?;
        } else {
            self.parse_type_ref()?;
        }
        let field = self.expect_ident()?;
        if !fields.insert(field.clone()) {
            return Err(format!("line {line}: duplicate field '{field}'"));
        }
        self.expect_punct('=')?;
        let number_line = self.peek_line();
        let number = self.expect_field_number()?;
        if number == 0 || number > 536_870_911 {
            return Err(format!(
                "line {number_line}: field number {number} is out of range"
            ));
        }
        if (19_000..=19_999).contains(&number) {
            return Err(format!(
                "line {number_line}: field number {number} is reserved for protobuf internals"
            ));
        }
        if !numbers.insert(number) {
            return Err(format!(
                "line {number_line}: duplicate field number {number}"
            ));
        }
        if self.peek() == Some(&Token::Punct('[')) {
            self.skip_group('[', ']')?;
        }
        self.expect_punct(';')
    }

    fn expect_field_number(&mut self) -> Result<u64, String> {
        match self.bump() {
            Some((Token::Number(value), line)) => value
                .parse::<u64>()
                .map_err(|_| format!("line {line}: invalid field number")),
            Some((other, line)) => Err(format!(
                "line {line}: expected field number, found {other:?}"
            )),
            None => self.error("expected field number, found end of input"),
        }
    }

    fn parse_enum(&mut self) -> Result<(), String> {
        let line = self.peek_line();
        let name = self.expect_ident()?;
        self.register_type(&name)?;
        self.expect_punct('{')?;
        let mut values = HashSet::new();
        let mut first = true;
        while self.peek() != Some(&Token::Punct('}')) {
            if self.peek().is_none() {
                return Err(format!("line {line}: unclosed enum '{name}'"));
            }
            if let Some(Token::Ident(keyword)) = self.peek().cloned()
                && (keyword == "option" || keyword == "reserved")
            {
                self.bump();
                self.skip_statement()?;
                continue;
            }
            let value_line = self.peek_line();
            let value = self.expect_ident()?;
            if !values.insert(value.clone()) {
                return Err(format!("line {value_line}: duplicate enum value '{value}'"));
            }
            self.expect_punct('=')?;
            let mut negative = false;
            if self.peek() == Some(&Token::Punct('-')) {
                self.bump();
                negative = true;
            }
            let number = match self.bump() {
                Some((Token::Number(raw), _)) => raw
                    .parse::<i64>()
                    .map_err(|_| format!("line {value_line}: invalid enum number"))?,
                Some((other, err_line)) => {
                    return Err(format!(
                        "line {err_line}: expected enum number, found {other:?}"
                    ));
                }
                None => return self.error("expected enum number"),
            };
            let number = if negative { -number } else { number };
            if self.proto3 && first && number != 0 {
                return Err(format!(
                    "line {value_line}: first enum value in proto3 must be 0"
                ));
            }
            first = false;
            if self.peek() == Some(&Token::Punct('[')) {
                self.skip_group('[', ']')?;
            }
            self.expect_punct(';')?;
        }
        self.expect_punct('}')
    }

    fn parse_service(&mut self) -> Result<(), String> {
        let line = self.peek_line();
        let name = self.expect_ident()?;
        self.expect_punct('{')?;
        let mut methods = HashSet::new();
        while self.peek() != Some(&Token::Punct('}')) {
            if self.peek().is_none() {
                return Err(format!("line {line}: unclosed service '{name}'"));
            }
            if let Some(Token::Ident(keyword)) = self.peek().cloned() {
                if keyword == "option" {
                    self.bump();
                    self.skip_statement()?;
                    continue;
                }
                if keyword == "rpc" {
                    self.bump();
                    let rpc_line = self.peek_line();
                    let method = self.expect_ident()?;
                    if !methods.insert(method.clone()) {
                        return Err(format!("line {rpc_line}: duplicate rpc '{method}'"));
                    }
                    self.parse_rpc_type()?;
                    self.expect_keyword("returns")?;
                    self.parse_rpc_type()?;
                    if self.peek() == Some(&Token::Punct('{')) {
                        self.skip_group('{', '}')?;
                    } else {
                        self.expect_punct(';')?;
                    }
                    continue;
                }
            }
            return self.error("expected 'rpc' or 'option' in service");
        }
        self.expect_punct('}')
    }

    fn parse_rpc_type(&mut self) -> Result<(), String> {
        self.expect_punct('(')?;
        if let Some(Token::Ident(word)) = self.peek()
            && word == "stream"
        {
            self.bump();
        }
        self.parse_type_ref()?;
        self.expect_punct(')')
    }

    fn parse_extend(&mut self) -> Result<(), String> {
        let line = self.peek_line();
        self.parse_type_ref()?;
        self.expect_punct('{')?;
        let mut fields = HashSet::new();
        let mut numbers = HashSet::new();
        while self.peek() != Some(&Token::Punct('}')) {
            if self.peek().is_none() {
                return Err(format!("line {line}: unclosed extend block"));
            }
            self.parse_field(&mut fields, &mut numbers)?;
        }
        self.expect_punct('}')
    }

    fn skip_statement(&mut self) -> Result<(), String> {
        let line = self.peek_line();
        let mut stack: Vec<char> = Vec::new();
        loop {
            let Some((token, token_line)) = self.bump() else {
                return Err(format!("line {line}: expected ';' before end of input"));
            };
            match token {
                Token::Punct(';') if stack.is_empty() => return Ok(()),
                Token::Punct('{') | Token::Punct('[') | Token::Punct('(') => {
                    let ch = match token {
                        Token::Punct(ch) => ch,
                        _ => unreachable!(),
                    };
                    stack.push(ch);
                }
                Token::Punct('}') | Token::Punct(']') | Token::Punct(')') => {
                    if stack.is_empty() {
                        return Err(format!("line {token_line}: expected ';' before '}}'"));
                    }
                    stack.pop();
                }
                _ => {}
            }
        }
    }

    fn skip_group(&mut self, open: char, close: char) -> Result<(), String> {
        let line = self.peek_line();
        let Some(Token::Punct(actual)) = self.peek().cloned() else {
            return self.error(format!("expected '{open}'"));
        };
        if actual != open {
            return self.error(format!("expected '{open}'"));
        }
        self.bump();
        let mut depth = 1usize;
        while let Some((token, token_line)) = self.bump() {
            match token {
                Token::Punct(ch) if ch == open => depth += 1,
                Token::Punct(ch) if ch == close => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(());
                    }
                }
                _ => {
                    let _ = token_line;
                }
            }
        }
        Err(format!("line {line}: unclosed '{open}'"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_proto() {
        assert!(validate("syntax = \"proto3\";\nmessage User { string id = 1; }\n").is_empty());
        assert_eq!(validate("message User { string id = ; }").len(), 1);
        assert_eq!(
            validate("message User { string id = 1; string name = 1; }").len(),
            1
        );
        assert_eq!(
            validate("syntax = \"proto3\"; enum E { A = 1; B = 2; }").len(),
            1
        );
    }
}
