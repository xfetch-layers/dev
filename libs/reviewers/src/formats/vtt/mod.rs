// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

pub(super) fn validate(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    let mut index = 0;
    while index < lines.len() && lines[index].trim().is_empty() {
        index += 1;
    }
    if index >= lines.len() {
        return vec!["missing WEBVTT header".to_string()];
    }
    if !lines[index].starts_with("WEBVTT") {
        errors.push("line 1: missing WEBVTT header".to_string());
    }
    index += 1;
    while index < lines.len() && !lines[index].trim().is_empty() {
        index += 1;
    }
    let mut previous_start: Option<u64> = None;

    while index < lines.len() {
        while index < lines.len() && lines[index].trim().is_empty() {
            index += 1;
        }
        if index >= lines.len() {
            break;
        }
        let block_start = index + 1;
        let first = lines[index].trim();
        if first == "NOTE" || first.starts_with("NOTE ") || first == "STYLE" || first == "REGION" {
            while index < lines.len() && !lines[index].trim().is_empty() {
                index += 1;
            }
            continue;
        }
        let mut timing = None;
        if first.contains("-->") {
            timing = Some((first, block_start));
        } else {
            index += 1;
            if index < lines.len() && lines[index].contains("-->") {
                timing = Some((lines[index].trim(), index + 1));
            }
        }
        let Some((timing_text, timing_line)) = timing else {
            errors.push(format!("line {block_start}: missing cue timing line"));
            while index < lines.len() && !lines[index].trim().is_empty() {
                index += 1;
            }
            continue;
        };
        match parse_timing(timing_text) {
            Ok((start, end)) => {
                if start >= end {
                    errors.push(format!("line {timing_line}: cue end must be after start"));
                }
                if let Some(previous) = previous_start
                    && start < previous
                {
                    errors.push(format!(
                        "line {timing_line}: cue starts before previous cue"
                    ));
                }
                previous_start = Some(start);
            }
            Err(message) => errors.push(format!("line {timing_line}: {message}")),
        }
        while index < lines.len() && !lines[index].trim().is_empty() {
            index += 1;
        }
    }
    errors
}

fn parse_timing(line: &str) -> Result<(u64, u64), &'static str> {
    let (start, end) = line.split_once("-->").ok_or("missing '-->'")?;
    let start = parse_time(start.trim())?;
    let end_token = end.split_whitespace().next().ok_or("missing end time")?;
    let end = parse_time(end_token)?;
    Ok((start, end))
}

fn parse_time(value: &str) -> Result<u64, &'static str> {
    let (clock, millis) = value
        .split_once('.')
        .ok_or("time must include milliseconds")?;
    if millis.len() != 3 || !millis.chars().all(|ch| ch.is_ascii_digit()) {
        return Err("milliseconds must be three digits");
    }
    let parts: Vec<&str> = clock.split(':').collect();
    let (hours, minutes, seconds) = match parts.as_slice() {
        [minutes, seconds] => ("0", *minutes, *seconds),
        [hours, minutes, seconds] => (*hours, *minutes, *seconds),
        _ => return Err("time must be MM:SS.mmm or HH:MM:SS.mmm"),
    };
    let hours = hours.parse::<u64>().map_err(|_| "invalid hours")?;
    let minutes = minutes.parse::<u64>().map_err(|_| "invalid minutes")?;
    let seconds = seconds.parse::<u64>().map_err(|_| "invalid seconds")?;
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
    fn validates_vtt() {
        let valid = "WEBVTT\n\n00:01.000 --> 00:02.000\nHello\n\nNOTE ignored\n";
        assert!(validate(valid).is_empty());
        assert_eq!(
            validate("WEBVTT\n\n1\n00:00:02.000 --> 00:00:01.000\nHi\n").len(),
            1
        );
        assert_eq!(validate("00:01.000 --> 00:02.000\nHi\n").len(), 1);
    }
}
