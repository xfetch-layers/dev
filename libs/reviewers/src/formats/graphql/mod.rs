// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashSet;

pub(super) fn validate(text: &str) -> Vec<String> {
    match validate_text(text) {
        Ok(()) => Vec::new(),
        Err(err) => vec![format!("GraphQL: {err}")],
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Name(String),
    Punct(char),
    Value(String),
}

fn validate_text(text: &str) -> Result<(), String> {
    let tokens = lex(text)?;
    let mut parser = Parser {
        tokens,
        pos: 0,
        types: HashSet::new(),
        operations: HashSet::new(),
        fragments: HashSet::new(),
        spreads: Vec::new(),
    };
    parser.parse_document()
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
            '\r' | ',' | '\t' | ' ' | '\u{feff}' => pos += 1,
            '#' => {
                while pos < chars.len() && chars[pos] != '\n' {
                    pos += 1;
                }
            }
            '"' => {
                let start_line = line;
                if chars.get(pos + 1) == Some(&'"') && chars.get(pos + 2) == Some(&'"') {
                    pos += 3;
                    let mut closed = false;
                    while pos < chars.len() {
                        if chars[pos] == '\\'
                            && pos + 3 < chars.len()
                            && chars[pos + 1] == '"'
                            && chars[pos + 2] == '"'
                            && chars[pos + 3] == '"'
                        {
                            pos += 4;
                            continue;
                        }
                        if chars[pos] == '\n' {
                            line += 1;
                        }
                        if chars[pos] == '"'
                            && chars.get(pos + 1) == Some(&'"')
                            && chars.get(pos + 2) == Some(&'"')
                        {
                            pos += 3;
                            closed = true;
                            break;
                        }
                        pos += 1;
                    }
                    if !closed {
                        return Err(format!("line {start_line}: unclosed block string"));
                    }
                } else {
                    pos += 1;
                    let mut closed = false;
                    let mut escaped = false;
                    while pos < chars.len() {
                        let ch = chars[pos];
                        pos += 1;
                        if ch == '\n' {
                            line += 1;
                        }
                        if escaped {
                            escaped = false;
                            continue;
                        }
                        if ch == '\\' {
                            escaped = true;
                        } else if ch == '"' {
                            closed = true;
                            break;
                        }
                    }
                    if !closed {
                        return Err(format!("line {start_line}: unclosed string"));
                    }
                }
                tokens.push((Token::Value("\"".to_string()), start_line));
            }
            '0'..='9' | '-' => {
                let start = pos;
                pos += 1;
                while pos < chars.len()
                    && (chars[pos].is_ascii_alphanumeric() || matches!(chars[pos], '.' | '+' | '-'))
                {
                    pos += 1;
                }
                let value: String = chars[start..pos].iter().collect();
                tokens.push((Token::Value(value), line));
            }
            '.' if chars.get(pos + 1) == Some(&'.') && chars.get(pos + 2) == Some(&'.') => {
                tokens.push((Token::Punct('.'), line));
                pos += 3;
            }
            c if c.is_alphabetic() || c == '_' => {
                let start = pos;
                pos += 1;
                while pos < chars.len() && (chars[pos].is_alphanumeric() || chars[pos] == '_') {
                    pos += 1;
                }
                let name: String = chars[start..pos].iter().collect();
                tokens.push((Token::Name(name), line));
            }
            c if matches!(
                c,
                '{' | '}' | '(' | ')' | '[' | ']' | ':' | '!' | '=' | '@' | '$' | '|' | '&'
            ) =>
            {
                tokens.push((Token::Punct(c), line));
                pos += 1;
            }
            other => {
                return Err(format!("line {line}: unexpected character '{other}'"));
            }
        }
    }
    Ok(tokens)
}

struct Parser {
    tokens: Vec<(Token, usize)>,
    pos: usize,
    types: HashSet<String>,
    operations: HashSet<String>,
    fragments: HashSet<String>,
    spreads: Vec<(String, usize)>,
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

    fn expect_name(&mut self) -> Result<String, String> {
        match self.bump() {
            Some((Token::Name(name), _)) => Ok(name),
            Some((other, line)) => Err(format!("line {line}: expected name, found {other:?}")),
            None => self.error("expected name, found end of input"),
        }
    }

    fn parse_document(&mut self) -> Result<(), String> {
        while self.peek().is_some() {
            self.parse_definition(false)?;
        }
        for (name, line) in &self.spreads {
            if !self.fragments.contains(name) {
                return Err(format!("line {line}: undefined fragment '{name}'"));
            }
        }
        Ok(())
    }

    fn parse_definition(&mut self, extension: bool) -> Result<(), String> {
        if self.peek() == Some(&Token::Punct('{')) {
            return self.parse_selection_set();
        }
        let keyword = self.expect_name()?;
        match keyword.as_str() {
            "query" | "mutation" | "subscription" => self.parse_operation(&keyword),
            "fragment" => self.parse_fragment(),
            "type" | "interface" | "input" => self.parse_object_type(&keyword, extension),
            "enum" => self.parse_enum(extension),
            "scalar" => {
                let name = self.expect_name()?;
                self.register_type(&name, extension)?;
                self.parse_directives()?;
                Ok(())
            }
            "union" => self.parse_union(extension),
            "schema" => self.parse_schema(),
            "directive" => self.parse_directive_definition(),
            "extend" => self.parse_definition(true),
            _ => Err(format!(
                "line {}: unexpected definition keyword '{keyword}'",
                self.peek_line()
            )),
        }
    }

    fn register_type(&mut self, name: &str, extension: bool) -> Result<(), String> {
        if !extension && !self.types.insert(name.to_string()) {
            return self.error(format!("duplicate type definition '{name}'"));
        }
        Ok(())
    }

    fn parse_operation(&mut self, kind: &str) -> Result<(), String> {
        let line = self.peek_line();
        if let Some(Token::Name(name)) = self.peek() {
            let name = name.clone();
            self.bump();
            if !self.operations.insert(name.clone()) {
                return Err(format!("line {line}: duplicate operation '{name}'"));
            }
        } else if kind == "query" && self.peek() == Some(&Token::Punct('{')) {
        }
        if self.peek() == Some(&Token::Punct('(')) {
            self.parse_variables()?;
        }
        self.parse_directives()?;
        if self.peek() != Some(&Token::Punct('{')) {
            return self.error("expected selection set for operation");
        }
        self.parse_selection_set()
    }

    fn parse_variables(&mut self) -> Result<(), String> {
        self.expect_punct('(')?;
        let mut seen = HashSet::new();
        while self.peek() != Some(&Token::Punct(')')) {
            self.expect_punct('$')?;
            let line = self.peek_line();
            let name = self.expect_name()?;
            if !seen.insert(name.clone()) {
                return Err(format!("line {line}: duplicate variable '${name}'"));
            }
            self.expect_punct(':')?;
            self.parse_type()?;
            if self.peek() == Some(&Token::Punct('=')) {
                self.bump();
                self.parse_value()?;
            }
            self.parse_directives()?;
            if self.peek().is_none() {
                return self.error("unclosed variable definitions");
            }
        }
        self.expect_punct(')')
    }

    fn parse_fragment(&mut self) -> Result<(), String> {
        let line = self.peek_line();
        let name = self.expect_name()?;
        if !self.fragments.insert(name.clone()) {
            return Err(format!("line {line}: duplicate fragment '{name}'"));
        }
        match self.bump() {
            Some((Token::Name(word), _)) if word == "on" => {}
            _ => return self.error("expected 'on' after fragment name"),
        }
        self.expect_name()?;
        self.parse_directives()?;
        if self.peek() != Some(&Token::Punct('{')) {
            return self.error("expected selection set for fragment");
        }
        self.parse_selection_set()
    }

    fn parse_object_type(&mut self, keyword: &str, extension: bool) -> Result<(), String> {
        let line = self.peek_line();
        let name = self.expect_name()?;
        if !extension && !self.types.insert(name.clone()) {
            return Err(format!("line {line}: duplicate type definition '{name}'"));
        }
        if keyword == "type"
            && matches!(self.peek(), Some(Token::Name(word)) if word == "implements")
        {
            self.bump();
            let _ = self.peek();
            while let Some(Token::Name(word)) = self.peek() {
                if matches!(word.as_str(), "implements" | "type" | "interface") {
                    break;
                }
                self.bump();
                if self.peek() == Some(&Token::Punct('&')) {
                    self.bump();
                } else {
                    break;
                }
            }
        }
        self.parse_directives()?;
        self.expect_punct('{')?;
        let mut fields = HashSet::new();
        while self.peek() != Some(&Token::Punct('}')) {
            if self.peek().is_none() {
                return self.error(format!("unclosed definition for '{name}'"));
            }
            let field_line = self.peek_line();
            let field = self.expect_name()?;
            if !fields.insert(field.clone()) {
                return Err(format!(
                    "line {field_line}: duplicate field '{field}' in '{name}'"
                ));
            }
            if self.peek() == Some(&Token::Punct('(')) {
                self.parse_arguments_definition()?;
            }
            if self.peek() == Some(&Token::Punct(':')) {
                self.bump();
                self.parse_type()?;
            } else if keyword == "input" {
                return self.error(format!("input field '{field}' is missing a type"));
            }
            self.parse_directives()?;
        }
        self.expect_punct('}')
    }

    fn parse_arguments_definition(&mut self) -> Result<(), String> {
        self.expect_punct('(')?;
        let mut seen = HashSet::new();
        while self.peek() != Some(&Token::Punct(')')) {
            if self.peek().is_none() {
                return self.error("unclosed argument definitions");
            }
            let line = self.peek_line();
            let name = self.expect_name()?;
            if !seen.insert(name.clone()) {
                return Err(format!("line {line}: duplicate argument '{name}'"));
            }
            self.expect_punct(':')?;
            self.parse_type()?;
            if self.peek() == Some(&Token::Punct('=')) {
                self.bump();
                self.parse_value()?;
            }
            self.parse_directives()?;
        }
        self.expect_punct(')')
    }

    fn parse_type(&mut self) -> Result<(), String> {
        if self.peek() == Some(&Token::Punct('[')) {
            self.bump();
            self.parse_type()?;
            self.expect_punct(']')?;
        } else {
            self.expect_name()?;
        }
        if self.peek() == Some(&Token::Punct('!')) {
            self.bump();
        }
        Ok(())
    }

    fn parse_enum(&mut self, extension: bool) -> Result<(), String> {
        let line = self.peek_line();
        let name = self.expect_name()?;
        if !extension && !self.types.insert(name.clone()) {
            return Err(format!("line {line}: duplicate type definition '{name}'"));
        }
        self.parse_directives()?;
        self.expect_punct('{')?;
        let mut values = HashSet::new();
        while self.peek() != Some(&Token::Punct('}')) {
            if self.peek().is_none() {
                return self.error(format!("unclosed enum '{name}'"));
            }
            let value_line = self.peek_line();
            let value = self.expect_name()?;
            if !matches!(value.as_str(), "true" | "false" | "null") && !values.insert(value.clone())
            {
                return Err(format!("line {value_line}: duplicate enum value '{value}'"));
            }
            self.parse_directives()?;
        }
        self.expect_punct('}')
    }

    fn parse_union(&mut self, extension: bool) -> Result<(), String> {
        let line = self.peek_line();
        let name = self.expect_name()?;
        if !extension && !self.types.insert(name.clone()) {
            return Err(format!("line {line}: duplicate type definition '{name}'"));
        }
        self.parse_directives()?;
        if self.peek() == Some(&Token::Punct('=')) {
            self.bump();
            if self.peek() == Some(&Token::Punct('|')) {
                self.bump();
            }
            loop {
                self.expect_name()?;
                if self.peek() == Some(&Token::Punct('|')) {
                    self.bump();
                } else {
                    break;
                }
            }
        }
        Ok(())
    }

    fn parse_schema(&mut self) -> Result<(), String> {
        self.parse_directives()?;
        if self.peek() == Some(&Token::Punct('{')) {
            self.bump();
            while self.peek() != Some(&Token::Punct('}')) {
                if self.peek().is_none() {
                    return self.error("unclosed schema definition");
                }
                self.expect_name()?;
                self.expect_punct(':')?;
                self.expect_name()?;
            }
            self.expect_punct('}')?;
        }
        Ok(())
    }

    fn parse_directive_definition(&mut self) -> Result<(), String> {
        self.expect_punct('@')?;
        self.expect_name()?;
        if self.peek() == Some(&Token::Punct('(')) {
            self.parse_arguments_definition()?;
        }
        if let Some(Token::Name(word)) = self.peek()
            && word == "repeatable"
        {
            self.bump();
        }
        match self.bump() {
            Some((Token::Name(word), _)) if word == "on" => {}
            _ => return self.error("expected 'on' in directive definition"),
        }
        if self.peek() == Some(&Token::Punct('|')) {
            self.bump();
        }
        loop {
            self.expect_name()?;
            if self.peek() == Some(&Token::Punct('|')) {
                self.bump();
            } else {
                break;
            }
        }
        Ok(())
    }

    fn parse_selection_set(&mut self) -> Result<(), String> {
        self.expect_punct('{')?;
        while self.peek() != Some(&Token::Punct('}')) {
            if self.peek().is_none() {
                return self.error("unclosed selection set");
            }
            if self.peek() == Some(&Token::Punct('.')) {
                self.bump();
                if let Some(Token::Name(word)) = self.peek()
                    && word == "on"
                {
                    self.bump();
                    self.expect_name()?;
                    self.parse_directives()?;
                    self.parse_selection_set()?;
                    continue;
                }
                let line = self.peek_line();
                let name = self.expect_name()?;
                self.spreads.push((name, line));
                self.parse_directives()?;
                continue;
            }
            if self.peek() == Some(&Token::Punct('@')) {
                self.parse_directives()?;
                continue;
            }
            let line = self.peek_line();
            let first = self.expect_name()?;
            if self.peek() == Some(&Token::Punct(':')) {
                self.bump();
                let _field = self.expect_name()?;
            } else {
                let _field = first;
            }
            if self.peek() == Some(&Token::Punct('(')) {
                self.parse_call_arguments()?;
            }
            self.parse_directives()?;
            if self.peek() == Some(&Token::Punct('{')) {
                self.parse_selection_set()?;
            }
            if self.peek_line() < line {
                return self.error("invalid field");
            }
        }
        self.expect_punct('}')
    }

    fn parse_directives(&mut self) -> Result<(), String> {
        while self.peek() == Some(&Token::Punct('@')) {
            self.bump();
            self.expect_name()?;
            if self.peek() == Some(&Token::Punct('(')) {
                self.parse_call_arguments()?;
            }
        }
        Ok(())
    }

    fn parse_call_arguments(&mut self) -> Result<(), String> {
        self.expect_punct('(')?;
        let mut seen = HashSet::new();
        while self.peek() != Some(&Token::Punct(')')) {
            if self.peek().is_none() {
                return self.error("unclosed argument list");
            }
            let line = self.peek_line();
            let name = self.expect_name()?;
            if !seen.insert(name.clone()) {
                return Err(format!("line {line}: duplicate argument '{name}'"));
            }
            self.expect_punct(':')?;
            self.parse_value()?;
        }
        self.expect_punct(')')
    }

    fn parse_value(&mut self) -> Result<(), String> {
        match self.bump() {
            Some((Token::Punct('['), _)) => {
                while self.peek() != Some(&Token::Punct(']')) {
                    if self.peek().is_none() {
                        return self.error("unclosed list value");
                    }
                    self.parse_value()?;
                }
                self.expect_punct(']')
            }
            Some((Token::Punct('{'), _)) => {
                while self.peek() != Some(&Token::Punct('}')) {
                    if self.peek().is_none() {
                        return self.error("unclosed object value");
                    }
                    self.expect_name()?;
                    self.expect_punct(':')?;
                    self.parse_value()?;
                }
                self.expect_punct('}')
            }
            Some((Token::Punct('$'), _)) => {
                self.expect_name()?;
                Ok(())
            }
            Some((Token::Punct(punctuation), line)) if matches!(punctuation, '-' | '.') => {
                Err(format!("line {line}: invalid value '{punctuation}'"))
            }
            Some((Token::Name(_), _)) | Some((Token::Value(_), _)) => Ok(()),
            Some((other, line)) => Err(format!("line {line}: expected value, found {other:?}")),
            None => self.error("expected value"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_graphql() {
        assert!(validate("query { user { id } }").is_empty());
        assert!(validate("type User {\n  id: ID!\n}\n").is_empty());
        assert_eq!(validate("query { user { id }").len(), 1);
        assert!(validate("query Q($id: ID!) { user(id: $id) { name } }").is_empty());
    }

    #[test]
    fn rejects_duplicate_fields() {
        assert_eq!(validate("type User { id: ID id: ID }").len(), 1);
        assert_eq!(validate("query { user { ...Missing } }").len(), 1);
    }
}
