// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::{HashMap, HashSet};

pub(super) fn validate(text: &str) -> Vec<String> {
    validate_ics(text)
}

#[derive(Default)]
struct Component {
    name: String,
    line: usize,
    properties: HashSet<String>,
}

fn validate_ics(text: &str) -> Vec<String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut errors = Vec::new();
    let lines = unfold(text);
    let mut stack: Vec<Component> = Vec::new();
    let mut uids: HashMap<String, usize> = HashMap::new();
    let mut saw_calendar = false;
    for (line_no, line) in lines {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let (name, rest) = match parse_property(trimmed) {
            Ok(parts) => parts,
            Err(err) => {
                errors.push(format!("line {line_no}: {err}"));
                continue;
            }
        };
        let upper = name.to_ascii_uppercase();
        if upper == "BEGIN" {
            if rest.is_empty() {
                errors.push(format!("line {line_no}: empty component name"));
                continue;
            }
            let component = rest.to_ascii_uppercase();
            if stack.is_empty() && component == "VCALENDAR" {
                saw_calendar = true;
            }
            stack.push(Component {
                name: component,
                line: line_no,
                properties: HashSet::new(),
            });
            continue;
        }
        if upper == "END" {
            let closing = rest.to_ascii_uppercase();
            let Some(component) = stack.pop() else {
                errors.push(format!("line {line_no}: END:{closing} without BEGIN"));
                continue;
            };
            if component.name != closing {
                errors.push(format!(
                    "line {line_no}: END:{closing} does not match BEGIN:{} from line {}",
                    component.name, component.line
                ));
            }
            check_component(&component, line_no, &mut errors);
            continue;
        }
        let Some(component) = stack.last_mut() else {
            errors.push(format!("line {line_no}: property outside component"));
            continue;
        };
        component.properties.insert(upper.clone());
        if component.name == "VCALENDAR"
            && !matches!(
                upper.as_str(),
                "VERSION" | "PRODID" | "CALSCALE" | "METHOD" | "X-WR-CALNAME" | "NAME"
            )
            && !matches!(
                upper.as_str(),
                "X-WR-TIMEZONE"
                    | "COLOR"
                    | "DESCRIPTION"
                    | "LAST-MODIFIED"
                    | "URL"
                    | "REFRESH-INTERVAL"
                    | "SOURCE"
            )
        {
            errors.push(format!(
                "line {line_no}: property '{name}' is not valid directly in VCALENDAR"
            ));
        }
        match upper.as_str() {
            "UID" => {
                if rest.is_empty() {
                    errors.push(format!("line {line_no}: UID is empty"));
                } else if let Some(previous) = uids.insert(rest.to_string(), line_no) {
                    errors.push(format!(
                        "line {line_no}: duplicate UID '{rest}' (first at line {previous})"
                    ));
                }
            }
            "DTSTAMP" => {
                if !valid_datetime(&rest, true) {
                    errors.push(format!("line {line_no}: invalid DTSTAMP '{rest}'"));
                }
            }
            "DTSTART" | "DTEND" | "DUE" | "CREATED" | "LAST-MODIFIED" => {
                if !valid_datetime(&rest, false) && !valid_date(&rest) {
                    errors.push(format!("line {line_no}: invalid {upper} '{rest}'"));
                }
            }
            "VERSION" => {
                if rest != "2.0" {
                    errors.push(format!(
                        "line {line_no}: unsupported iCalendar VERSION '{rest}'"
                    ));
                }
            }
            "PRODID" if rest.is_empty() => {
                errors.push(format!("line {line_no}: PRODID is empty"));
            }
            _ => {}
        }
    }
    if let Some(component) = stack.last() {
        errors.push(format!(
            "line {}: unclosed component '{}'",
            component.line, component.name
        ));
    }
    if !saw_calendar {
        errors.push("missing VCALENDAR component".to_string());
    }
    errors
}

fn unfold(text: &str) -> Vec<(usize, String)> {
    let mut lines: Vec<(usize, String)> = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        if raw.starts_with([' ', '\t']) {
            if let Some((_, previous)) = lines.last_mut() {
                previous.push_str(&raw[1..]);
            } else {
                lines.push((index + 1, raw.to_string()));
            }
        } else {
            lines.push((index + 1, raw.to_string()));
        }
    }
    lines
}

fn parse_property(line: &str) -> Result<(String, String), String> {
    let mut quote = false;
    let mut escaped = false;
    let mut colon = None;
    for (index, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == '"' {
            quote = !quote;
            continue;
        }
        if ch == ':' && !quote {
            colon = Some(index);
            break;
        }
    }
    if quote {
        return Err("unclosed quoted parameter".to_string());
    }
    let Some(colon) = colon else {
        return Err("property missing ':'".to_string());
    };
    let head = &line[..colon];
    let value = line[colon + 1..].to_string();
    let name_end = head.find(';').unwrap_or(head.len());
    let name = head[..name_end].trim();
    if name.is_empty()
        || !name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
    {
        return Err(format!("invalid property name '{name}'"));
    }
    if name_end < head.len() {
        let params = &head[name_end + 1..];
        for param in params.split(';') {
            if param.trim().is_empty() {
                continue;
            }
            let Some((key, value)) = param.split_once('=') else {
                return Err(format!("invalid parameter '{param}'"));
            };
            if key.trim().is_empty() || value.trim().is_empty() {
                return Err(format!("invalid parameter '{param}'"));
            }
        }
    }
    Ok((name.to_string(), value))
}

fn check_component(component: &Component, line: usize, errors: &mut Vec<String>) {
    let required: &[&str] = match component.name.as_str() {
        "VCALENDAR" => &["VERSION", "PRODID"],
        "VEVENT" => &["UID", "DTSTAMP", "DTSTART"],
        "VTODO" | "VJOURNAL" => &["UID", "DTSTAMP"],
        "VALARM" => &["ACTION", "TRIGGER"],
        "VTIMEZONE" => &["TZID"],
        _ => &[],
    };
    for property in required {
        if !component.properties.contains(*property) {
            errors.push(format!(
                "line {line}: {} is missing required property {property}",
                component.name
            ));
        }
    }
}

fn valid_date(value: &str) -> bool {
    value.len() == 8 && value.chars().all(|ch| ch.is_ascii_digit())
}

fn valid_datetime(value: &str, require_utc: bool) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() < 15 {
        return false;
    }
    if !bytes[..8].iter().all(|byte| byte.is_ascii_digit()) {
        return false;
    }
    if bytes[8] != b'T' && bytes[8] != b't' {
        return false;
    }
    if !bytes[9..15].iter().all(|byte| byte.is_ascii_digit()) {
        return false;
    }
    let two = |high: u8, low: u8| (high - b'0') * 10 + (low - b'0');
    let month = two(bytes[4], bytes[5]);
    let day = two(bytes[6], bytes[7]);
    let hour = two(bytes[9], bytes[10]);
    let minute = two(bytes[11], bytes[12]);
    let second = two(bytes[13], bytes[14]);
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 60
    {
        return false;
    }
    let rest = &bytes[15..];
    if rest.is_empty() {
        return !require_utc;
    }
    if rest.len() == 1 && (rest[0] == b'Z' || rest[0] == b'z') {
        return true;
    }
    if require_utc || rest.len() != 5 || !matches!(rest[0], b'+' | b'-') {
        return false;
    }
    if !rest[1..].iter().all(|byte| byte.is_ascii_digit()) {
        return false;
    }
    two(rest[1], rest[2]) <= 23 && two(rest[3], rest[4]) <= 59
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_ics() {
        let valid = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Dev//EN\r\nBEGIN:VEVENT\r\nUID:1\r\nDTSTAMP:20261216T100000Z\r\nDTSTART:20261217T100000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        assert!(validate(valid).is_empty(), "{:?}", validate(valid));
        assert_eq!(validate("BEGIN:VCALENDAR\nEND:VCALENDAR\n").len(), 2);
        assert_eq!(
            validate("BEGIN:VCALENDAR\nVERSION:2.0\nPRODID:x\nBEGIN:VEVENT\nUID:1\nDTSTAMP:bad\nDTSTART:20261217\nEND:VEVENT\nEND:VCALENDAR\n").len(),
            1
        );
        assert_eq!(
            validate("BEGIN:VCALENDAR\nVERSION:2.0\nPRODID:x\n").len(),
            1
        );
        let offset = "BEGIN:VCALENDAR\nVERSION:2.0\nPRODID:x\nBEGIN:VEVENT\nUID:1\nDTSTAMP:20261216T100000Z\nDTSTART:20261217T100000+0200\nEND:VEVENT\nEND:VCALENDAR\n";
        assert!(validate(offset).is_empty(), "{:?}", validate(offset));
        let invalid = "BEGIN:VCALENDAR\nVERSION:2.0\nPRODID:x\nBEGIN:VEVENT\nUID:1\nDTSTAMP:20261216T100000Z\nDTSTART:20261340T250000Z\nEND:VEVENT\nEND:VCALENDAR\n";
        assert_eq!(validate(invalid).len(), 1);
    }
}
