// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

pub(super) fn validate(text: &str) -> Vec<String> {
    validate_with(text, b',')
}

pub(super) fn validate_with(text: &str, delimiter: u8) -> Vec<String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let delimiter = delimiter as char;
    let chars: Vec<char> = text.chars().collect();
    let mut errors = Vec::new();
    let mut pos = 0usize;
    let mut line = 1usize;
    let mut width: Option<(usize, usize)> = None;
    while pos < chars.len() {
        let record_line = line;
        let mut fields = 0usize;
        let mut field = String::new();
        let mut started = false;
        let mut in_quotes = false;
        let mut closed_quote = false;
        let mut record_error: Option<String> = None;
        loop {
            let ch = chars.get(pos).copied();
            if in_quotes {
                match ch {
                    None => {
                        record_error = Some(format!("line {record_line}: unclosed quoted field"));
                        break;
                    }
                    Some('"') => {
                        if chars.get(pos + 1) == Some(&'"') {
                            field.push('"');
                            pos += 2;
                        } else {
                            in_quotes = false;
                            closed_quote = true;
                            pos += 1;
                        }
                    }
                    Some(other) => {
                        if other == '\n' {
                            line += 1;
                        }
                        field.push(other);
                        pos += 1;
                    }
                }
                continue;
            }
            match ch {
                None => {
                    if started || fields > 0 || !field.is_empty() {
                        fields += 1;
                        check_width(&mut width, &mut errors, fields, record_line);
                    }
                    break;
                }
                Some(c) if c == delimiter => {
                    started = true;
                    closed_quote = false;
                    fields += 1;
                    field.clear();
                    pos += 1;
                }
                Some('\n') => {
                    pos += 1;
                    line += 1;
                    if started || fields > 0 || !field.is_empty() {
                        if !closed_quote && field.starts_with('"') {
                            record_error =
                                Some(format!("line {record_line}: unclosed quoted field"));
                            break;
                        }
                        fields += 1;
                        check_width(&mut width, &mut errors, fields, record_line);
                    }
                    break;
                }
                Some('\r') if chars.get(pos + 1) == Some(&'\n') => {
                    pos += 2;
                    line += 1;
                    if started || fields > 0 || !field.is_empty() {
                        fields += 1;
                        check_width(&mut width, &mut errors, fields, record_line);
                    }
                    break;
                }
                Some('"') if field.is_empty() && !closed_quote => {
                    started = true;
                    in_quotes = true;
                    pos += 1;
                }
                Some('"') => {
                    record_error = Some(format!("line {line}: unexpected quote in unquoted field"));
                    break;
                }
                Some(other) if closed_quote => {
                    record_error = Some(format!(
                        "line {line}: unexpected character '{other}' after closing quote"
                    ));
                    break;
                }
                Some(other) => {
                    started = true;
                    field.push(other);
                    pos += 1;
                }
            }
        }
        if let Some(err) = record_error {
            errors.push(err);
            break;
        }
        if pos >= chars.len() {
            break;
        }
    }
    errors
}

fn check_width(
    width: &mut Option<(usize, usize)>,
    errors: &mut Vec<String>,
    fields: usize,
    line: usize,
) {
    match *width {
        None => *width = Some((fields, line)),
        Some((expected, first)) if expected != fields => {
            errors.push(format!(
                "line {line}: expected {expected} fields (line {first}), found {fields}"
            ));
        }
        Some(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_csv() {
        assert!(validate("id,name\n1,dev\n").is_empty());
        assert_eq!(validate("id,name\n1\n").len(), 1);
        assert_eq!(validate("id,name\n\"1,dev\n").len(), 1);
        assert!(validate("id,name\n1,\"dev, ops\"\n").is_empty());
    }

    #[test]
    fn validates_tsv() {
        assert!(validate_with("id\tname\n1\tdev\n", b'\t').is_empty());
        assert_eq!(validate_with("id\tname\n1\tdev\textra\n", b'\t').len(), 1);
    }
}
