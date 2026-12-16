// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::{BTreeSet, HashMap};

pub(super) fn validate(text: &str) -> Vec<String> {
    validate_po(text)
}

#[derive(Default)]
struct Entry {
    line: usize,
    msgctxt: Option<String>,
    msgid: Option<String>,
    msgid_plural: Option<String>,
    msgstr: Option<String>,
    plurals: HashMap<usize, String>,
}

fn validate_po(text: &str) -> Vec<String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut errors = Vec::new();
    let mut entry = Entry::default();
    let mut active: Option<(String, usize)> = None;
    let mut keys: HashMap<(Option<String>, String), usize> = HashMap::new();
    for (index, raw) in text.lines().enumerate() {
        let line_no = index + 1;
        let line = raw.trim();
        if line.is_empty() {
            finish_entry(&mut entry, &mut keys, &mut errors);
            active = None;
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        if line.starts_with('"') {
            let Some((keyword, start_line)) = active.clone() else {
                errors.push(format!(
                    "line {line_no}: string continuation without keyword"
                ));
                continue;
            };
            match parse_quoted(line, line_no) {
                Ok(value) => {
                    if let Some(err) = append_value(&mut entry, &keyword, &value) {
                        errors.push(format!("line {start_line}: {err}"));
                    }
                }
                Err(err) => errors.push(err),
            }
            continue;
        }
        let keyword_end = line
            .find(|ch: char| ch.is_whitespace() || ch == '"')
            .unwrap_or(line.len());
        let keyword = &line[..keyword_end];
        let rest = line[keyword_end..].trim();
        let valid_keyword = keyword == "msgctxt"
            || keyword == "msgid"
            || keyword == "msgid_plural"
            || keyword == "msgstr"
            || (keyword.starts_with("msgstr[") && keyword.ends_with(']'));
        if !valid_keyword {
            errors.push(format!("line {line_no}: unknown keyword '{keyword}'"));
            continue;
        }
        if entry.line == 0 {
            entry.line = line_no;
        }
        if active.is_some() && keyword != "msgstr" && keyword.starts_with("msgstr") {
            active = None;
        }
        let value = if rest.is_empty() {
            String::new()
        } else {
            match parse_quoted(rest, line_no) {
                Ok(value) => value,
                Err(err) => {
                    errors.push(err);
                    continue;
                }
            }
        };
        if keyword == "msgstr" && rest.is_empty() {
            errors.push(format!("line {line_no}: msgstr requires a string literal"));
        }
        if let Some(err) = set_value(&mut entry, keyword, &value, line_no) {
            errors.push(err);
        }
        active = Some((keyword.to_string(), line_no));
    }
    finish_entry(&mut entry, &mut keys, &mut errors);
    errors
}

fn set_value(entry: &mut Entry, keyword: &str, value: &str, line: usize) -> Option<String> {
    if keyword == "msgstr" {
        if entry.msgstr.is_some() {
            return Some(format!("line {line}: duplicate msgstr"));
        }
        entry.msgstr = Some(value.to_string());
        return None;
    }
    if let Some(index) = keyword.strip_prefix("msgstr[") {
        let index = index.trim_end_matches(']');
        let Ok(index) = index.parse::<usize>() else {
            return Some(format!("line {line}: invalid plural index"));
        };
        if entry.plurals.insert(index, value.to_string()).is_some() {
            return Some(format!("line {line}: duplicate msgstr[{index}]"));
        }
        return None;
    }
    let slot = match keyword {
        "msgctxt" => &mut entry.msgctxt,
        "msgid" => &mut entry.msgid,
        "msgid_plural" => &mut entry.msgid_plural,
        _ => return Some(format!("line {line}: invalid keyword '{keyword}'")),
    };
    if slot.is_some() {
        return Some(format!("line {line}: duplicate {keyword}"));
    }
    *slot = Some(value.to_string());
    None
}

fn append_value(entry: &mut Entry, keyword: &str, value: &str) -> Option<String> {
    if let Some(text) = keyword.strip_prefix("msgstr[")
        && let Ok(index) = text.trim_end_matches(']').parse::<usize>()
    {
        if let Some(slot) = entry.plurals.get_mut(&index) {
            slot.push_str(value);
            return None;
        }
        return Some("continued string has no keyword".to_string());
    }
    let slot = match keyword {
        "msgctxt" => entry.msgctxt.as_mut(),
        "msgid" => entry.msgid.as_mut(),
        "msgid_plural" => entry.msgid_plural.as_mut(),
        "msgstr" => entry.msgstr.as_mut(),
        _ => None,
    };
    let Some(slot) = slot else {
        return Some("continued string has no keyword".to_string());
    };
    slot.push_str(value);
    None
}

fn parse_quoted(raw: &str, line: usize) -> Result<String, String> {
    if !raw.starts_with('"') {
        return Err(format!("line {line}: expected quoted string"));
    }
    let mut chars = raw.chars();
    chars.next();
    let mut output = String::new();
    let mut escaped = false;
    for ch in chars {
        if escaped {
            match ch {
                'n' => output.push('\n'),
                't' => output.push('\t'),
                'r' => output.push('\r'),
                '\\' => output.push('\\'),
                '"' => output.push('"'),
                other => output.push(other),
            }
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            return Ok(output);
        } else {
            output.push(ch);
        }
    }
    Err(format!("line {line}: unclosed string literal"))
}

fn finish_entry(
    entry: &mut Entry,
    keys: &mut HashMap<(Option<String>, String), usize>,
    errors: &mut Vec<String>,
) {
    if entry.msgid.is_none() {
        if entry.msgstr.is_some() || entry.msgctxt.is_some() || !entry.plurals.is_empty() {
            errors.push(format!("line {}: entry without msgid", entry.line));
        }
        *entry = Entry::default();
        return;
    }
    let msgid = entry.msgid.clone().unwrap_or_default();
    let key = (entry.msgctxt.clone(), msgid.clone());
    if let Some(previous) = keys.insert(key, entry.line) {
        errors.push(format!(
            "line {}: duplicate message '{}' (first at line {previous})",
            entry.line, msgid
        ));
    }
    if entry.msgid_plural.is_some() {
        if entry.msgstr.is_some() {
            errors.push(format!(
                "line {}: plural entry must use msgstr[N]",
                entry.line
            ));
        }
        let mut indices: Vec<usize> = entry.plurals.keys().copied().collect();
        indices.sort_unstable();
        if indices.len() < 2 || indices != (0..indices.len()).collect::<Vec<_>>() {
            errors.push(format!(
                "line {}: plural entry needs contiguous msgstr[0..n] with at least two forms",
                entry.line
            ));
        }
        let plural_id = entry.msgid_plural.clone().unwrap_or_default();
        let expected = placeholders(&plural_id);
        for (index, value) in &entry.plurals {
            let actual = placeholders(value);
            if actual != expected {
                errors.push(format!(
                    "line {}: placeholders in msgstr[{index}] do not match msgid_plural",
                    entry.line
                ));
            }
        }
    } else {
        if !entry.plurals.is_empty() {
            errors.push(format!(
                "line {}: msgstr[N] used without msgid_plural",
                entry.line
            ));
        }
        match &entry.msgstr {
            None => errors.push(format!("line {}: entry without msgstr", entry.line)),
            Some(value) => {
                let expected = placeholders(&msgid);
                let actual = placeholders(value);
                if actual != expected {
                    errors.push(format!(
                        "line {}: placeholders in msgstr do not match msgid",
                        entry.line
                    ));
                }
            }
        }
    }
    *entry = Entry::default();
}

fn placeholders(text: &str) -> BTreeSet<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut found = BTreeSet::new();
    let mut index = 0usize;
    while index < chars.len() {
        if chars[index] != '%' {
            index += 1;
            continue;
        }
        index += 1;
        if chars.get(index) == Some(&'%') {
            index += 1;
            continue;
        }
        let start = index;
        while index < chars.len()
            && matches!(
                chars[index],
                '-' | '+' | ' ' | '#' | '0' | '\'' | '.' | '*' | '1'..='9' | '$'
            )
        {
            index += 1;
        }
        while index < chars.len() && chars[index].is_ascii_digit() {
            index += 1;
        }
        if let Some(conversion) = chars.get(index) {
            found.insert(format!(
                "{}%{conversion}",
                chars[start..index].iter().collect::<String>()
            ));
            index += 1;
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_po() {
        let valid = "msgid \"\"\nmsgstr \"\"\n\nmsgid \"Hello %s\"\nmsgstr \"Hola %s\"\n";
        assert!(validate(valid).is_empty(), "{:?}", validate(valid));
        assert_eq!(validate("msgid \"Hello\"\n").len(), 1);
        assert_eq!(
            validate("msgid \"Hello %s\"\nmsgstr \"Hola %d\"\n").len(),
            1
        );
        assert_eq!(validate("msgid \"unclosed\n").len(), 1);
        assert_eq!(
            validate("msgid \"a\"\nmsgstr \"b\"\n\nmsgid \"a\"\nmsgstr \"c\"\n").len(),
            1
        );
    }
}
