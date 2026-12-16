// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

struct Hunk {
    old_remaining: isize,
    new_remaining: isize,
    old_expected: isize,
    new_expected: isize,
    start_line: usize,
}

pub(super) fn validate(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let mut hunk: Option<Hunk> = None;
    for (index, line) in text.lines().enumerate() {
        let line_number = index + 1;
        if let Some(current) = hunk.as_mut()
            && current.old_remaining == 0
            && current.new_remaining == 0
        {
            hunk = None;
        }
        if let Some(current) = hunk.as_mut() {
            match line.as_bytes().first().copied() {
                Some(b' ') => {
                    current.old_remaining -= 1;
                    current.new_remaining -= 1;
                }
                Some(b'-') => current.old_remaining -= 1,
                Some(b'+') => current.new_remaining -= 1,
                Some(b'\\') => {}
                _ => {
                    errors.push(format!(
                        "line {line_number}: hunk line must start with ' ', '-', '+' or '\\'"
                    ));
                    continue;
                }
            }
            if current.old_remaining < 0 || current.new_remaining < 0 {
                errors.push(format!(
                    "line {line_number}: hunk has more lines than declared by header at line {}",
                    current.start_line
                ));
                hunk = None;
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("@@ ") {
            match parse_header(rest) {
                Ok((old_count, new_count)) => {
                    hunk = Some(Hunk {
                        old_remaining: old_count,
                        new_remaining: new_count,
                        old_expected: old_count,
                        new_expected: new_count,
                        start_line: line_number,
                    });
                }
                Err(message) => errors.push(format!("line {line_number}: {message}")),
            }
        } else if line.starts_with("@@") {
            errors.push(format!("line {line_number}: malformed hunk header"));
        }
    }
    if let Some(current) = hunk
        && (current.old_remaining != 0 || current.new_remaining != 0)
    {
        errors.push(format!(
            "line {}: hunk expected {} old and {} new lines, found {} old and {} new",
            current.start_line,
            current.old_expected,
            current.new_expected,
            current.old_expected - current.old_remaining,
            current.new_expected - current.new_remaining
        ));
    }
    errors
}

fn parse_header(rest: &str) -> Result<(isize, isize), &'static str> {
    let end = rest.find(" @@").ok_or("malformed hunk header")?;
    let mut tokens = rest[..end].split_whitespace();
    let old = tokens.next().ok_or("missing old range")?;
    let new = tokens.next().ok_or("missing new range")?;
    if tokens.next().is_some() {
        return Err("unexpected range in hunk header");
    }
    let old = parse_range(
        old.strip_prefix('-')
            .ok_or("old range must start with '-'")?,
    )?;
    let new = parse_range(
        new.strip_prefix('+')
            .ok_or("new range must start with '+'")?,
    )?;
    Ok((old, new))
}

fn parse_range(value: &str) -> Result<isize, &'static str> {
    let mut parts = value.split(',');
    let start = parts.next().ok_or("missing range start")?;
    start.parse::<isize>().map_err(|_| "invalid range start")?;
    match parts.next() {
        Some(count) => count.parse::<isize>().map_err(|_| "invalid range count"),
        None => Ok(1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_unified_diff() {
        let diff = "--- a/file.txt\n+++ b/file.txt\n@@ -1,2 +1,2 @@\n-old\n+new\n context\n";
        assert!(validate(diff).is_empty());
        let wrong = "@@ -1,2 +1,2 @@\n-old\n+new\n";
        assert_eq!(validate(wrong).len(), 1);
        assert_eq!(validate("@@ -0,0 +1 @@\n+only\n").len(), 0);
        assert_eq!(validate("@@ bad @@\n").len(), 1);
    }
}
