// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashSet;

use super::util::line_number;

const VOID: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

const OPTIONAL_END: &[&str] = &[
    "html", "head", "body", "p", "li", "dt", "dd", "option", "optgroup", "tr", "td", "th", "thead",
    "tbody", "tfoot", "colgroup", "rt", "rp",
];

pub(super) fn validate(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let mut stack: Vec<(String, usize)> = Vec::new();
    let mut ids: HashSet<String> = HashSet::new();
    let mut references: Vec<(String, usize)> = Vec::new();
    let bytes = text.as_bytes();
    let mut index = 0;

    while index < bytes.len() {
        if bytes[index] != b'<' {
            index += 1;
            continue;
        }
        if text[index..].starts_with("<!--") {
            match text[index + 4..].find("-->") {
                Some(end) => index += 4 + end + 3,
                None => {
                    errors.push(format!(
                        "line {}: unclosed HTML comment",
                        line_number(text, index)
                    ));
                    break;
                }
            }
            continue;
        }
        if text[index..].starts_with("<!") || text[index..].starts_with("<?") {
            match text[index + 2..].find('>') {
                Some(end) => index += 2 + end + 1,
                None => {
                    errors.push(format!(
                        "line {}: unclosed HTML declaration",
                        line_number(text, index)
                    ));
                    break;
                }
            }
            continue;
        }

        let start = index;
        let closing = text[index..].starts_with("</");
        let mut cursor = index + if closing { 2 } else { 1 };
        let name_start = cursor;
        if !bytes.get(cursor).is_some_and(u8::is_ascii_alphabetic) {
            index += 1;
            continue;
        }
        while cursor < bytes.len()
            && (bytes[cursor].is_ascii_alphanumeric()
                || matches!(bytes[cursor], b'-' | b':' | b'_'))
        {
            cursor += 1;
        }
        if cursor == name_start {
            index += 1;
            continue;
        }
        let name = text[name_start..cursor].to_ascii_lowercase();
        let attr_start = cursor;
        let mut quote: Option<u8> = None;
        let mut self_closing = false;
        let mut tag_end = None;
        while cursor < bytes.len() {
            let byte = bytes[cursor];
            if let Some(open) = quote {
                if byte == open {
                    quote = None;
                }
            } else if byte == b'"' || byte == b'\'' {
                quote = Some(byte);
            } else if byte == b'>' {
                let mut probe = cursor;
                while probe > start && bytes[probe - 1].is_ascii_whitespace() {
                    probe -= 1;
                }
                self_closing = probe > start && bytes[probe - 1] == b'/';
                tag_end = Some(cursor);
                break;
            }
            cursor += 1;
        }
        let Some(tag_end) = tag_end else {
            errors.push(format!(
                "line {}: unclosed <{name}> tag",
                line_number(text, start)
            ));
            break;
        };
        index = tag_end + 1;

        if !closing {
            let mut seen_attrs: HashSet<String> = HashSet::new();
            for (attr_name, attr_value, offset) in parse_attributes(&text[attr_start..tag_end]) {
                let attr_line = line_number(text, attr_start + offset);
                if !seen_attrs.insert(attr_name.clone()) {
                    errors.push(format!(
                        "line {attr_line}: duplicate attribute '{attr_name}' on <{name}>"
                    ));
                }
                if attr_name == "id" && !attr_value.is_empty() {
                    if !ids.insert(attr_value.clone()) {
                        errors.push(format!("line {attr_line}: duplicate id '{attr_value}'"));
                    }
                } else if matches!(attr_name.as_str(), "href" | "for") {
                    if let Some(target) = attr_value.strip_prefix('#')
                        && !target.is_empty()
                    {
                        references.push((target.to_string(), attr_line));
                    } else if attr_name == "for" && !attr_value.is_empty() {
                        references.push((attr_value.clone(), attr_line));
                    }
                }
            }
        }

        if closing {
            if let Some(position) = stack.iter().rposition(|(open, _)| *open == name) {
                while stack.len() > position + 1 {
                    if let Some((child, offset)) = stack.pop()
                        && !OPTIONAL_END.contains(&child.as_str())
                    {
                        errors.push(format!(
                            "line {}: unclosed <{child}>",
                            line_number(text, offset)
                        ));
                    }
                }
                stack.pop();
            } else {
                errors.push(format!(
                    "line {}: unexpected closing tag </{name}>",
                    line_number(text, start)
                ));
            }
        } else if !self_closing && !VOID.contains(&name.as_str()) {
            stack.push((name.clone(), start));
            if matches!(name.as_str(), "script" | "style") {
                let lower = text[index..].to_ascii_lowercase();
                match lower.find(&format!("</{name}")) {
                    Some(position) => index += position,
                    None => {
                        errors.push(format!(
                            "line {}: unclosed <{name}>",
                            line_number(text, start)
                        ));
                        stack.pop();
                        break;
                    }
                }
            }
        }
    }

    while let Some((name, offset)) = stack.pop() {
        if !OPTIONAL_END.contains(&name.as_str()) {
            errors.push(format!(
                "line {}: unclosed <{name}>",
                line_number(text, offset)
            ));
        }
    }
    for (target, line) in references {
        if !ids.contains(&target) {
            errors.push(format!("line {line}: unresolved reference '#{target}'"));
        }
    }
    errors
}

fn parse_attributes(input: &str) -> Vec<(String, String, usize)> {
    let bytes = input.as_bytes();
    let mut attrs = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        while index < bytes.len() && (bytes[index].is_ascii_whitespace() || bytes[index] == b'/') {
            index += 1;
        }
        if index >= bytes.len() {
            break;
        }
        let start = index;
        while index < bytes.len()
            && !bytes[index].is_ascii_whitespace()
            && !matches!(bytes[index], b'=' | b'/' | b'>')
        {
            index += 1;
        }
        if index == start {
            index += 1;
            continue;
        }
        let name = input[start..index].to_ascii_lowercase();
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        let mut value = String::new();
        if index < bytes.len() && bytes[index] == b'=' {
            index += 1;
            while index < bytes.len() && bytes[index].is_ascii_whitespace() {
                index += 1;
            }
            if index < bytes.len() && matches!(bytes[index], b'"' | b'\'') {
                let quote = bytes[index];
                index += 1;
                let value_start = index;
                while index < bytes.len() && bytes[index] != quote {
                    index += 1;
                }
                value = input[value_start..index].to_string();
                if index < bytes.len() {
                    index += 1;
                }
            } else {
                let value_start = index;
                while index < bytes.len()
                    && !bytes[index].is_ascii_whitespace()
                    && !matches!(bytes[index], b'/' | b'>')
                {
                    index += 1;
                }
                value = input[value_start..index].to_string();
            }
        }
        attrs.push((name, value, start));
    }
    attrs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_html() {
        assert!(
            validate(
                "<!doctype html>\n<html><body><h1>Title</h1><br><p>text</p><script>let x = '<div>';</script></body></html>"
            )
            .is_empty()
        );
        assert!(validate("<ul><li>one<li>two</ul>").is_empty());
        assert_eq!(validate("<div><span></div>").len(), 1);
        assert_eq!(validate("<div></span></div>").len(), 1);
        assert!(validate("<div><p>open</div>").is_empty());
        assert_eq!(validate("<div><span>open</div>").len(), 1);
        assert!(validate("<a href=\"#s\">go</a><div id=\"s\"></div>").is_empty());
        assert_eq!(validate("<div id=\"a\" id=\"b\"></div>").len(), 1);
        assert_eq!(
            validate("<div id=\"a\"></div><div id=\"a\"></div>").len(),
            1
        );
        assert_eq!(validate("<a href=\"#missing\">go</a>").len(), 1);
    }
}
