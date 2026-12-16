// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

pub(super) fn validate(text: &str) -> Vec<String> {
    match validate_sql(text) {
        Ok(()) => Vec::new(),
        Err(err) => vec![format!("SQL: {err}")],
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Word(String),
    Punct(char),
}

fn validate_sql(text: &str) -> Result<(), String> {
    let tokens = lex(text)?;
    let mut statements: Vec<Vec<(Token, usize)>> = Vec::new();
    let mut current = Vec::new();
    let mut stack: Vec<(char, usize)> = Vec::new();
    for (token, line) in tokens {
        if let Token::Punct(ch) = &token {
            match ch {
                '(' | '[' => stack.push((*ch, line)),
                ')' | ']' => {
                    let open = if *ch == ')' { '(' } else { '[' };
                    let Some((expected, open_line)) = stack.pop() else {
                        return Err(format!("line {line}: unexpected '{ch}'"));
                    };
                    if expected != open {
                        return Err(format!(
                            "line {line}: '{ch}' does not match '{expected}' opened at line {open_line}"
                        ));
                    }
                }
                ';' if stack.is_empty() => {
                    if !current.is_empty() {
                        statements.push(std::mem::take(&mut current));
                    }
                    continue;
                }
                _ => {}
            }
        }
        current.push((token, line));
    }
    if let Some((open, line)) = stack.last() {
        return Err(format!("line {line}: unclosed '{open}'"));
    }
    if !current.is_empty() {
        statements.push(current);
    }
    for statement in statements {
        validate_statement(&statement)?;
    }
    Ok(())
}

fn validate_statement(statement: &[(Token, usize)]) -> Result<(), String> {
    let Some((Token::Word(first), line)) = statement.first() else {
        return Err(format!(
            "line {}: expected statement keyword",
            statement[0].1
        ));
    };
    let keyword = first.to_ascii_uppercase();
    const STARTERS: &[&str] = &[
        "SELECT",
        "INSERT",
        "UPDATE",
        "DELETE",
        "CREATE",
        "ALTER",
        "DROP",
        "WITH",
        "PRAGMA",
        "BEGIN",
        "COMMIT",
        "ROLLBACK",
        "EXPLAIN",
        "GRANT",
        "REVOKE",
        "VACUUM",
        "ANALYZE",
        "ATTACH",
        "DETACH",
        "CALL",
        "DO",
        "MERGE",
        "REPLACE",
        "TRUNCATE",
        "VALUES",
        "TABLE",
        "SHOW",
        "USE",
        "SET",
        "COMMENT",
        "COPY",
        "LOCK",
        "PREPARE",
        "EXECUTE",
        "DEALLOCATE",
        "REFRESH",
        "START",
        "SAVEPOINT",
        "RELEASE",
        "LISTEN",
        "UNLISTEN",
        "NOTIFY",
    ];
    if !STARTERS.contains(&keyword.as_str()) {
        return Err(format!(
            "line {line}: unexpected statement keyword '{first}'"
        ));
    }
    if keyword == "SELECT" {
        let next = statement.get(1).map(|(token, _)| token);
        let invalid = match next {
            None => true,
            Some(Token::Word(word)) => matches!(
                word.to_ascii_uppercase().as_str(),
                "FROM"
                    | "WHERE"
                    | "GROUP"
                    | "ORDER"
                    | "LIMIT"
                    | "OFFSET"
                    | "HAVING"
                    | "UNION"
                    | "INTO"
            ),
            Some(Token::Punct(ch)) => matches!(ch, ';' | ')' | ','),
        };
        if invalid {
            return Err(format!(
                "line {line}: SELECT requires a projection expression"
            ));
        }
        if let Some(index) = statement.iter().position(
            |(token, _)| matches!(token, Token::Word(word) if word.eq_ignore_ascii_case("FROM")),
        ) {
            let table = statement.get(index + 1).map(|(token, _)| token);
            let missing_table = match table {
                None => true,
                Some(Token::Word(word)) => matches!(
                    word.to_ascii_uppercase().as_str(),
                    "WHERE"
                        | "GROUP"
                        | "ORDER"
                        | "LIMIT"
                        | "OFFSET"
                        | "HAVING"
                        | "UNION"
                        | "JOIN"
                        | "ON"
                ),
                Some(Token::Punct(ch)) => matches!(ch, ';' | ')' | ','),
            };
            if missing_table {
                return Err(format!("line {line}: FROM requires a table expression"));
            }
        }
    }
    Ok(())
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
            '-' if chars.get(pos + 1) == Some(&'-') => {
                while pos < chars.len() && chars[pos] != '\n' {
                    pos += 1;
                }
            }
            '/' if chars.get(pos + 1) == Some(&'*') => {
                let start_line = line;
                pos += 2;
                let mut depth = 1usize;
                while pos < chars.len() && depth > 0 {
                    if chars[pos] == '\n' {
                        line += 1;
                        pos += 1;
                    } else if chars[pos] == '/' && chars.get(pos + 1) == Some(&'*') {
                        depth += 1;
                        pos += 2;
                    } else if chars[pos] == '*' && chars.get(pos + 1) == Some(&'/') {
                        depth -= 1;
                        pos += 2;
                    } else {
                        pos += 1;
                    }
                }
                if depth > 0 {
                    return Err(format!("line {start_line}: unclosed block comment"));
                }
            }
            '\'' | '"' | '`' => {
                let quote = ch;
                let start_line = line;
                pos += 1;
                let mut closed = false;
                while pos < chars.len() {
                    let current = chars[pos];
                    if current == quote {
                        if chars.get(pos + 1) == Some(&quote) {
                            pos += 2;
                            continue;
                        }
                        pos += 1;
                        closed = true;
                        break;
                    }
                    if current == '\n' {
                        line += 1;
                    }
                    pos += 1;
                }
                if !closed {
                    return Err(format!("line {start_line}: unclosed quoted string"));
                }
                tokens.push((Token::Word("'".to_string()), start_line));
            }
            '[' => {
                let start_line = line;
                pos += 1;
                let mut closed = false;
                while pos < chars.len() {
                    if chars[pos] == ']' {
                        pos += 1;
                        closed = true;
                        break;
                    }
                    if chars[pos] == '\n' {
                        line += 1;
                    }
                    pos += 1;
                }
                if !closed {
                    return Err(format!("line {start_line}: unclosed quoted identifier"));
                }
                tokens.push((Token::Word("[]".to_string()), start_line));
            }
            c if c.is_alphanumeric() || c == '_' => {
                let start = pos;
                pos += 1;
                while pos < chars.len() && (chars[pos].is_alphanumeric() || chars[pos] == '_') {
                    pos += 1;
                }
                let word: String = chars[start..pos].iter().collect();
                tokens.push((Token::Word(word), line));
            }
            c => {
                tokens.push((Token::Punct(c), line));
                pos += 1;
            }
        }
    }
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_sql() {
        assert!(validate("SELECT id FROM users WHERE active = true;").is_empty());
        assert_eq!(validate("SELECT FROM").len(), 1);
        assert_eq!(validate("SELECT id FROM").len(), 1);
        assert_eq!(validate("SELECT (id FROM users").len(), 1);
        assert_eq!(validate("SELECT 'unclosed FROM users").len(), 1);
    }
}
