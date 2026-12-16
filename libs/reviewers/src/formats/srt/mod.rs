// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

pub(super) fn validate(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    let mut index = 0;
    let mut expected_index = 1usize;
    let mut previous_start: Option<u64> = None;

    while index < lines.len() {
        while index < lines.len() && lines[index].trim().is_empty() {
            index += 1;
        }
        if index >= lines.len() {
            break;
        }
        let start_line = index + 1;
        let index_line = lines[index].trim();
        match index_line.parse::<usize>() {
            Ok(value) if value == expected_index => expected_index += 1,
            Ok(value) => {
                errors.push(format!(
                    "line {start_line}: expected subtitle index {expected_index}, found {value}"
                ));
                expected_index = value + 1;
            }
            Err(_) => {
                errors.push(format!(
                    "line {start_line}: subtitle index must be a number"
                ));
                index += 1;
                continue;
            }
        }
        index += 1;
        if index >= lines.len() {
            errors.push(format!("line {start_line}: missing timing line"));
            break;
        }
        let timing_line = index + 1;
        match parse_timing(lines[index]) {
            Ok((start, end)) => {
                if start >= end {
                    errors.push(format!(
                        "line {timing_line}: subtitle end must be after start"
                    ));
                }
                if let Some(previous) = previous_start
                    && start < previous
                {
                    errors.push(format!(
                        "line {timing_line}: subtitle starts before previous subtitle"
                    ));
                }
                previous_start = Some(start);
            }
            Err(message) => errors.push(format!("line {timing_line}: {message}")),
        }
        index += 1;
        let mut has_text = false;
        while index < lines.len() && !lines[index].trim().is_empty() {
            if !lines[index].trim().is_empty() {
                has_text = true;
            }
            index += 1;
        }
        if !has_text {
            errors.push(format!("line {start_line}: subtitle has no text"));
        }
    }
    errors
}

fn parse_timing(line: &str) -> Result<(u64, u64), &'static str> {
    let (start, end) = line
        .split_once("-->")
        .ok_or("missing '-->' in timing line")?;
    let start = parse_time(start.trim())?;
    let end_token = end.split_whitespace().next().ok_or("missing end time")?;
    let end = parse_time(end_token)?;
    Ok((start, end))
}

fn parse_time(value: &str) -> Result<u64, &'static str> {
    let normalized = value.replace('.', ",");
    let (clock, millis) = normalized
        .split_once(',')
        .ok_or("time must include milliseconds")?;
    if millis.len() != 3 || !millis.chars().all(|ch| ch.is_ascii_digit()) {
        return Err("milliseconds must be three digits");
    }
    let parts: Vec<&str> = clock.split(':').collect();
    if parts.len() != 3 {
        return Err("time must be HH:MM:SS,mmm");
    }
    let hours = parts[0].parse::<u64>().map_err(|_| "invalid hours")?;
    let minutes = parts[1].parse::<u64>().map_err(|_| "invalid minutes")?;
    let seconds = parts[2].parse::<u64>().map_err(|_| "invalid seconds")?;
    if minutes >= 60 || seconds >= 60 {
        return Err("minutes and seconds must be below 60");
    }
    let millis = millis.parse::<u64>().map_err(|_| "invalid milliseconds")?;
    Ok(((hours * 60 + minutes) * 60 + seconds) * 1000 + millis)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_srt() {
        let valid =
            "1\n00:00:01,000 --> 00:00:02,500\nHello\n\n2\n00:00:03,000 --> 00:00:04,000\nWorld\n";
        assert!(validate(valid).is_empty());
        assert_eq!(validate("1\n00:00:02,000 --> 00:00:01,000\nHi\n").len(), 1);
        assert_eq!(validate("2\n00:00:01,000 --> 00:00:02,000\nHi\n").len(), 1);
        assert_eq!(validate("1\n00:00:01,000 --> 00:00:02,000\n").len(), 1);
    }
}
