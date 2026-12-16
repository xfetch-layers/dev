// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashSet;

use super::json::Value;

pub(super) fn validate(text: &str) -> Vec<String> {
    match parse_all(text) {
        Ok(_) => Vec::new(),
        Err(err) => vec![format!("YAML: {err}")],
    }
}

pub(crate) fn parse(text: &str) -> Result<Value, String> {
    let values = parse_all(text).map_err(|err| format!("YAML: {err}"))?;
    Ok(values.into_iter().next().unwrap_or(Value::Null))
}

fn parse_all(text: &str) -> Result<Vec<Value>, String> {
    let docs = preprocess(text)?;
    let mut values = Vec::new();
    for lines in docs {
        values.push(parse_document(&lines)?);
    }
    Ok(values)
}

#[derive(Clone)]
struct Line {
    number: usize,
    indent: usize,
    content: String,
}

fn preprocess(text: &str) -> Result<Vec<Vec<Line>>, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut docs: Vec<Vec<Line>> = Vec::new();
    let mut current: Vec<Line> = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let number = index + 1;
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        let mut indent = 0usize;
        for ch in raw.chars() {
            match ch {
                ' ' => indent += 1,
                '\t' => return Err(format!("line {number}: tab character in indentation")),
                _ => break,
            }
        }
        let content = raw[indent..].trim_end().to_string();
        let trimmed = content.trim();
        if indent == 0 && trimmed.starts_with('%') {
            continue;
        }
        let is_start = indent == 0
            && trimmed.starts_with("---")
            && trimmed[3..]
                .chars()
                .next()
                .is_none_or(|ch| ch.is_whitespace());
        let is_end = indent == 0
            && trimmed.starts_with("...")
            && trimmed[3..]
                .chars()
                .next()
                .is_none_or(|ch| ch.is_whitespace());
        if is_start || is_end {
            if current
                .iter()
                .any(|line| !strip_comment(&line.content).trim().is_empty())
            {
                docs.push(std::mem::take(&mut current));
            } else {
                current.clear();
            }
            continue;
        }
        current.push(Line {
            number,
            indent,
            content,
        });
    }
    if current
        .iter()
        .any(|line| !strip_comment(&line.content).trim().is_empty())
    {
        docs.push(current);
    }
    if docs.is_empty() {
        docs.push(Vec::new());
    }
    Ok(docs)
}

struct Ctx {
    anchors: HashSet<String>,
}

fn parse_document(lines: &[Line]) -> Result<Value, String> {
    let start = skip_blank(lines, 0);
    if start >= lines.len() {
        return Ok(Value::Null);
    }
    let indent = lines[start].indent;
    let text = clean(&lines[start]);
    if text.is_empty() {
        return Ok(Value::Null);
    }
    let mut ctx = Ctx {
        anchors: HashSet::new(),
    };
    let (value, next) = if is_seq_item(&text) {
        parse_sequence(lines, start, indent, &mut ctx)?
    } else if find_colon(&text).is_some() {
        parse_mapping(lines, start, indent, None, &mut ctx)?
    } else {
        parse_value_with_nested(
            lines,
            start + 1,
            indent,
            &text,
            lines[start].number,
            &mut ctx,
        )?
    };
    let leftover = skip_blank(lines, next);
    if leftover < lines.len() {
        return Err(format!(
            "line {}: unexpected content after document value",
            lines[leftover].number
        ));
    }
    Ok(value)
}

fn skip_blank(lines: &[Line], mut index: usize) -> usize {
    while index < lines.len() && clean(&lines[index]).is_empty() {
        index += 1;
    }
    index
}

fn clean(line: &Line) -> String {
    strip_comment(&line.content).trim().to_string()
}

fn strip_comment(text: &str) -> &str {
    let mut in_single = false;
    let mut in_double = false;
    let mut escaped = false;
    let mut previous_ws = true;
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut index = 0;
    while index < chars.len() {
        let (byte, ch) = chars[index];
        if in_double {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_double = false;
            }
            previous_ws = false;
            index += 1;
            continue;
        }
        if in_single {
            if ch == '\'' {
                if chars.get(index + 1).is_some_and(|(_, next)| *next == '\'') {
                    index += 2;
                    continue;
                }
                in_single = false;
            }
            previous_ws = false;
            index += 1;
            continue;
        }
        match ch {
            '"' => in_double = true,
            '\'' => in_single = true,
            '#' if previous_ws => return &text[..byte],
            _ => {}
        }
        previous_ws = ch.is_whitespace();
        index += 1;
    }
    text
}

fn find_colon(text: &str) -> Option<usize> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut in_single = false;
    let mut in_double = false;
    let mut escaped = false;
    let mut depth = 0i32;
    let mut index = 0;
    while index < chars.len() {
        let (byte, ch) = chars[index];
        if in_double {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_double = false;
            }
            index += 1;
            continue;
        }
        if in_single {
            if ch == '\'' {
                if chars.get(index + 1).is_some_and(|(_, next)| *next == '\'') {
                    index += 2;
                    continue;
                }
                in_single = false;
            }
            index += 1;
            continue;
        }
        match ch {
            '"' => in_double = true,
            '\'' => in_single = true,
            '[' | '{' => depth += 1,
            ']' | '}' => depth -= 1,
            ':' if depth == 0 => {
                let next = chars.get(index + 1).map(|(_, ch)| *ch);
                if next.is_none_or(|ch| ch.is_whitespace()) {
                    return Some(byte);
                }
            }
            _ => {}
        }
        index += 1;
    }
    None
}

fn is_seq_item(text: &str) -> bool {
    text == "-" || text.starts_with("- ")
}

fn parse_mapping(
    lines: &[Line],
    mut index: usize,
    map_indent: usize,
    mut pending: Option<(String, usize)>,
    ctx: &mut Ctx,
) -> Result<(Value, usize), String> {
    let mut entries = Vec::new();
    let mut seen = HashSet::new();
    loop {
        let (text, line_no) = if let Some(pending) = pending.take() {
            pending
        } else {
            index = skip_blank(lines, index);
            if index >= lines.len() {
                break;
            }
            let line = &lines[index];
            if line.indent < map_indent {
                break;
            }
            if line.indent > map_indent {
                return Err(format!("line {}: unexpected indentation", line.number));
            }
            let text = clean(line);
            if text.is_empty() {
                index += 1;
                continue;
            }
            if is_seq_item(&text) {
                break;
            }
            index += 1;
            (text, line.number)
        };
        let Some(colon) = find_colon(&text) else {
            return Err(format!(
                "line {line_no}: expected mapping entry 'key: value'"
            ));
        };
        let key_raw = text[..colon].trim();
        let rest = text[colon + 1..].trim();
        if key_raw.is_empty() {
            return Err(format!("line {line_no}: empty mapping key"));
        }
        let key = parse_key(key_raw, line_no)?;
        if key != "<<" && !seen.insert(key.clone()) {
            return Err(format!("line {line_no}: duplicate key '{key}'"));
        }
        let value = if rest.is_empty() {
            let (value, next) = parse_nested_value(lines, index, map_indent, ctx)?;
            index = next;
            value
        } else {
            let (value, next) =
                parse_value_with_nested(lines, index, map_indent, rest, line_no, ctx)?;
            index = next;
            value
        };
        entries.push((key, value));
    }
    Ok((Value::Object(entries), index))
}

fn parse_nested_value(
    lines: &[Line],
    index: usize,
    parent_indent: usize,
    ctx: &mut Ctx,
) -> Result<(Value, usize), String> {
    let next = skip_blank(lines, index);
    if next >= lines.len() {
        return Ok((Value::Null, index));
    }
    let line = &lines[next];
    if line.indent > parent_indent {
        parse_block(lines, next, line.indent, ctx)
    } else if line.indent == parent_indent && is_seq_item(&clean(line)) {
        parse_sequence(lines, next, parent_indent, ctx)
    } else {
        Ok((Value::Null, index))
    }
}

fn parse_block(
    lines: &[Line],
    index: usize,
    indent: usize,
    ctx: &mut Ctx,
) -> Result<(Value, usize), String> {
    let start = skip_blank(lines, index);
    if start >= lines.len() {
        return Ok((Value::Null, start));
    }
    let text = clean(&lines[start]);
    if is_seq_item(&text) {
        parse_sequence(lines, start, indent, ctx)
    } else if find_colon(&text).is_some() {
        parse_mapping(lines, start, indent, None, ctx)
    } else {
        parse_value_with_nested(lines, start + 1, indent, &text, lines[start].number, ctx)
    }
}

fn parse_sequence(
    lines: &[Line],
    mut index: usize,
    seq_indent: usize,
    ctx: &mut Ctx,
) -> Result<(Value, usize), String> {
    let mut items = Vec::new();
    loop {
        index = skip_blank(lines, index);
        if index >= lines.len() {
            break;
        }
        let line = &lines[index];
        if line.indent < seq_indent {
            break;
        }
        if line.indent > seq_indent {
            return Err(format!(
                "line {}: unexpected indentation in sequence",
                line.number
            ));
        }
        let text = clean(line);
        if text.is_empty() {
            index += 1;
            continue;
        }
        if !is_seq_item(&text) {
            break;
        }
        let after_dash = &line.content[1..];
        let spaces = after_dash.len() - after_dash.trim_start().len();
        let rest = text[1..].trim();
        if rest.is_empty() {
            let (value, next) = parse_nested_value(lines, index + 1, seq_indent, ctx)?;
            items.push(value);
            index = next;
            continue;
        }
        let is_mapping = find_colon(rest).is_some()
            && !matches!(rest.chars().next(), Some('&') | Some('*') | Some('!'));
        if is_mapping {
            let key_col = line.indent + 1 + spaces;
            let (value, next) = parse_mapping(
                lines,
                index + 1,
                key_col,
                Some((rest.to_string(), line.number)),
                ctx,
            )?;
            items.push(value);
            index = next;
        } else {
            let (value, next) =
                parse_value_with_nested(lines, index + 1, seq_indent, rest, line.number, ctx)?;
            items.push(value);
            index = next;
        }
    }
    Ok((Value::Array(items), index))
}

fn parse_value_with_nested(
    lines: &[Line],
    mut index: usize,
    parent_indent: usize,
    raw: &str,
    line_no: usize,
    ctx: &mut Ctx,
) -> Result<(Value, usize), String> {
    let mut rest = raw.trim();
    loop {
        if let Some(after) = rest.strip_prefix('&') {
            let name_len = after
                .chars()
                .take_while(|ch| !ch.is_whitespace() && !matches!(ch, ',' | ']' | '}'))
                .count();
            if name_len == 0 {
                return Err(format!("line {line_no}: empty anchor name"));
            }
            let name: String = after.chars().take(name_len).collect();
            if !ctx.anchors.insert(name.clone()) {
                return Err(format!("line {line_no}: duplicate anchor '&{name}'"));
            }
            rest = after[name.len()..].trim();
            if rest.is_empty() {
                return parse_nested_value(lines, index, parent_indent, ctx);
            }
            continue;
        }
        if let Some(after) = rest.strip_prefix('!') {
            let tag_len = after.chars().take_while(|ch| !ch.is_whitespace()).count();
            rest = after[tag_len..].trim();
            if rest.is_empty() {
                return parse_nested_value(lines, index, parent_indent, ctx);
            }
            continue;
        }
        break;
    }
    if let Some(alias) = rest.strip_prefix('*') {
        let alias = alias.trim();
        if alias.is_empty() {
            return Err(format!("line {line_no}: empty alias"));
        }
        if !ctx.anchors.contains(alias) {
            return Err(format!("line {line_no}: unresolved alias '*{alias}'"));
        }
        return Ok((Value::Null, index));
    }
    let first = rest.chars().next().unwrap_or_default();
    if matches!(first, '|' | '>') {
        validate_block_header(rest, line_no)?;
        let mut cursor = index;
        while cursor < lines.len() {
            let line = &lines[cursor];
            if line.content.trim().is_empty() {
                cursor += 1;
                continue;
            }
            if line.indent > parent_indent {
                cursor += 1;
                continue;
            }
            break;
        }
        return Ok((Value::String(String::new()), cursor));
    }
    if matches!(first, '[' | '{') {
        let mut combined = rest.to_string();
        while flow_balance(&combined) > 0 {
            let next = skip_blank(lines, index);
            if next >= lines.len() {
                return Err(format!("line {line_no}: unclosed flow collection"));
            }
            combined.push(' ');
            combined.push_str(&clean(&lines[next]));
            index = next + 1;
        }
        let value = parse_flow(&combined, line_no)?;
        return Ok((value, index));
    }
    if matches!(first, '\'' | '"') {
        let (value, consumed) = parse_quoted(rest, line_no)?;
        if !rest[consumed..].trim().is_empty() {
            return Err(format!("line {line_no}: text after quoted scalar"));
        }
        return Ok((Value::String(value), index));
    }
    if find_colon(rest).is_some() {
        return Err(format!(
            "line {line_no}: mapping value contains an unquoted ': '"
        ));
    }
    Ok((parse_plain(rest, line_no)?, index))
}

fn validate_block_header(rest: &str, line_no: usize) -> Result<(), String> {
    let mut chars = rest.chars();
    chars.next();
    for ch in chars {
        if ch.is_whitespace() || matches!(ch, '+' | '-' | '1'..='9') {
            continue;
        }
        return Err(format!(
            "line {line_no}: invalid block scalar header '{rest}'"
        ));
    }
    Ok(())
}

fn parse_key(raw: &str, line_no: usize) -> Result<String, String> {
    let first = raw.chars().next().unwrap_or_default();
    if matches!(first, '\'' | '"') {
        let (value, consumed) = parse_quoted(raw, line_no)?;
        if !raw[consumed..].trim().is_empty() {
            return Err(format!("line {line_no}: invalid quoted key"));
        }
        return Ok(value);
    }
    if raw.starts_with('?') {
        return Err(format!(
            "line {line_no}: explicit complex keys are unsupported"
        ));
    }
    Ok(raw.to_string())
}

fn parse_quoted(raw: &str, line_no: usize) -> Result<(String, usize), String> {
    let chars: Vec<(usize, char)> = raw.char_indices().collect();
    let Some(&(_, quote)) = chars.first() else {
        return Err(format!("line {line_no}: empty quoted scalar"));
    };
    let mut output = String::new();
    let mut index = 1;
    while index < chars.len() {
        let (offset, ch) = chars[index];
        if quote == '"' && ch == '\\' {
            index += 1;
            let Some(&(_, escape)) = chars.get(index) else {
                return Err(format!("line {line_no}: incomplete escape"));
            };
            match escape {
                '"' => output.push('"'),
                '\\' => output.push('\\'),
                'n' => output.push('\n'),
                't' => output.push('\t'),
                'r' => output.push('\r'),
                'b' => output.push('\u{0008}'),
                'f' => output.push('\u{000c}'),
                '/' => output.push('/'),
                'u' => {
                    if index + 4 >= chars.len() {
                        return Err(format!("line {line_no}: incomplete unicode escape"));
                    }
                    let mut hex = String::new();
                    for entry in &chars[index + 1..=index + 4] {
                        hex.push(entry.1);
                    }
                    let code = u32::from_str_radix(&hex, 16)
                        .map_err(|_| format!("line {line_no}: invalid unicode escape"))?;
                    let decoded = char::from_u32(code)
                        .ok_or_else(|| format!("line {line_no}: invalid unicode scalar"))?;
                    output.push(decoded);
                    index += 4;
                }
                other => {
                    return Err(format!("line {line_no}: invalid escape '\\{other}'"));
                }
            }
            index += 1;
            continue;
        }
        if ch == quote {
            if quote == '\'' && chars.get(index + 1).is_some_and(|(_, next)| *next == '\'') {
                output.push('\'');
                index += 2;
                continue;
            }
            return Ok((output, offset + ch.len_utf8()));
        }
        output.push(ch);
        index += 1;
    }
    Err(format!("line {line_no}: unclosed quoted scalar"))
}

fn parse_plain(raw: &str, line_no: usize) -> Result<Value, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(Value::Null);
    }
    let first = trimmed.chars().next().unwrap();
    if matches!(first, '@' | '`') {
        return Err(format!(
            "line {line_no}: reserved indicator '{first}' starts plain scalar"
        ));
    }
    match trimmed {
        "~" | "null" | "Null" | "NULL" => return Ok(Value::Null),
        "true" | "True" | "TRUE" => return Ok(Value::Bool(true)),
        "false" | "False" | "FALSE" => return Ok(Value::Bool(false)),
        _ => {}
    }
    let normalized = trimmed.replace('_', "");
    if let Ok(value) = normalized.parse::<i64>() {
        return Ok(Value::Number(value as f64));
    }
    if let Ok(value) = normalized.parse::<f64>()
        && normalized.chars().any(|ch| ch.is_ascii_digit())
    {
        return Ok(Value::Number(value));
    }
    Ok(Value::String(trimmed.to_string()))
}

fn flow_balance(text: &str) -> i32 {
    let mut depth = 0;
    let mut in_single = false;
    let mut in_double = false;
    let mut escaped = false;
    let chars: Vec<char> = text.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        let ch = chars[index];
        if in_double {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_double = false;
            }
        } else if in_single {
            if ch == '\'' {
                if chars.get(index + 1) == Some(&'\'') {
                    index += 2;
                    continue;
                }
                in_single = false;
            }
        } else {
            match ch {
                '"' => in_double = true,
                '\'' => in_single = true,
                '[' | '{' => depth += 1,
                ']' | '}' => depth -= 1,
                _ => {}
            }
        }
        index += 1;
    }
    depth
}

fn parse_flow(text: &str, line_no: usize) -> Result<Value, String> {
    let mut parser = FlowParser {
        chars: text.chars().collect(),
        pos: 0,
        line_no,
    };
    parser.skip_ws();
    let value = parser.parse_value()?;
    parser.skip_ws();
    if parser.pos < parser.chars.len() {
        return Err(format!(
            "line {line_no}: trailing characters after flow value"
        ));
    }
    Ok(value)
}

struct FlowParser {
    chars: Vec<char>,
    pos: usize,
    line_no: usize,
}

impl FlowParser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += 1;
        Some(ch)
    }

    fn error<T>(&self, message: impl Into<String>) -> Result<T, String> {
        Err(format!("line {}: {}", self.line_no, message.into()))
    }

    fn skip_ws(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.bump();
        }
    }

    fn parse_value(&mut self) -> Result<Value, String> {
        self.skip_ws();
        match self.peek() {
            Some('[') => self.parse_array(),
            Some('{') => self.parse_object(),
            Some('"') => self.parse_double().map(Value::String),
            Some('\'') => self.parse_single().map(Value::String),
            Some(_) => {
                let raw = self.parse_plain_token(&[',', ']', '}', ':']);
                parse_plain(&raw, self.line_no)
            }
            None => self.error("unexpected end of flow collection"),
        }
    }

    fn parse_array(&mut self) -> Result<Value, String> {
        self.bump();
        let mut values = Vec::new();
        loop {
            self.skip_ws();
            if self.peek() == Some(']') {
                self.bump();
                return Ok(Value::Array(values));
            }
            if self.peek().is_none() {
                return self.error("unclosed flow sequence");
            }
            values.push(self.parse_value()?);
            self.skip_ws();
            match self.peek() {
                Some(',') => {
                    self.bump();
                }
                Some(']') => {
                    self.bump();
                    return Ok(Value::Array(values));
                }
                _ => return self.error("expected ',' or ']' in flow sequence"),
            }
        }
    }

    fn parse_object(&mut self) -> Result<Value, String> {
        self.bump();
        let mut entries = Vec::new();
        let mut seen = HashSet::new();
        loop {
            self.skip_ws();
            if self.peek() == Some('}') {
                self.bump();
                return Ok(Value::Object(entries));
            }
            if self.peek().is_none() {
                return self.error("unclosed flow mapping");
            }
            let key = match self.peek() {
                Some('"') => self.parse_double()?,
                Some('\'') => self.parse_single()?,
                _ => self.parse_plain_token(&[',', '}', ':']).trim().to_string(),
            };
            if key.is_empty() {
                return self.error("empty key in flow mapping");
            }
            self.skip_ws();
            let value = if self.peek() == Some(':') {
                self.bump();
                self.parse_value()?
            } else {
                Value::Null
            };
            if key != "<<" && !seen.insert(key.clone()) {
                return self.error(format!("duplicate key '{key}' in flow mapping"));
            }
            entries.push((key, value));
            self.skip_ws();
            match self.peek() {
                Some(',') => {
                    self.bump();
                }
                Some('}') => {
                    self.bump();
                    return Ok(Value::Object(entries));
                }
                _ => return self.error("expected ',' or '}' in flow mapping"),
            }
        }
    }

    fn parse_double(&mut self) -> Result<String, String> {
        self.bump();
        let mut output = String::new();
        let mut escaped = false;
        while let Some(ch) = self.bump() {
            if escaped {
                match ch {
                    'n' => output.push('\n'),
                    't' => output.push('\t'),
                    'r' => output.push('\r'),
                    '"' => output.push('"'),
                    '\\' => output.push('\\'),
                    '/' => output.push('/'),
                    other => output.push(other),
                }
                escaped = false;
                continue;
            }
            match ch {
                '\\' => escaped = true,
                '"' => return Ok(output),
                other => output.push(other),
            }
        }
        self.error("unclosed double-quoted string")
    }

    fn parse_single(&mut self) -> Result<String, String> {
        self.bump();
        let mut output = String::new();
        while let Some(ch) = self.bump() {
            if ch == '\'' {
                if self.peek() == Some('\'') {
                    self.bump();
                    output.push('\'');
                    continue;
                }
                return Ok(output);
            }
            output.push(ch);
        }
        self.error("unclosed single-quoted string")
    }

    fn parse_plain_token(&mut self, stops: &[char]) -> String {
        let mut output = String::new();
        while let Some(ch) = self.peek() {
            if stops.contains(&ch) {
                break;
            }
            output.push(ch);
            self.bump();
        }
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_yaml() {
        let text = "name: dev\nitems:\n  - one\n  - two\nconfig:\n  enabled: true\n  level: 2\n";
        assert!(validate(text).is_empty(), "{:?}", validate(text));
        assert!(validate("root:\n  list: [1, 2, {a: true}]\n").is_empty());
    }

    #[test]
    fn rejects_invalid_yaml() {
        assert_eq!(validate("a: 1\na: 2\n").len(), 1);
        assert_eq!(validate("a:\n\tb: 1\n").len(), 1);
        assert_eq!(validate("a: *missing\n").len(), 1);
        assert_eq!(validate("a: [1, 2\n").len(), 1);
    }

    #[test]
    fn parses_nested_values() {
        let value = parse("server:\n  host: localhost\n  ports: [80, 443]\n").unwrap();
        assert_eq!(
            value
                .get("server")
                .and_then(|v| v.get("host"))
                .and_then(Value::as_str),
            Some("localhost")
        );
    }
}
