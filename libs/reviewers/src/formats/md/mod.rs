// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

mod slug;

use std::collections::HashMap;
use std::collections::hash_map::Entry;

pub use slug::{heading_slugs, slugify};

pub fn validate(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let mut fence: Option<(char, usize, usize)> = None;
    let mut has_title = false;
    let mut emphasis = Emphasis::default();
    let mut previous_heading: Option<usize> = None;
    let mut seen_headings: HashMap<String, usize> = HashMap::new();
    let mut table: Option<TableState> = None;
    let mut references = ReferenceState::default();

    let lines: Vec<&str> = text.lines().collect();
    let front_matter = front_matter_range(&lines);

    for (index, raw_line) in lines.iter().enumerate() {
        let line_number = index + 1;
        let line = if line_number == 1 {
            raw_line.trim_start_matches('\u{feff}')
        } else {
            raw_line
        };

        if let Some((start, end)) = front_matter
            && index >= start
            && index <= end
        {
            continue;
        }

        let trimmed = line.trim_start();
        if let Some((character, count)) = fence_marker(trimmed) {
            emphasis.flush(&mut errors);
            match fence {
                None => fence = Some((character, count, line_number)),
                Some((open_character, open_count, _))
                    if character == open_character && count >= open_count =>
                {
                    fence = None;
                }
                Some(_) => {}
            }
            continue;
        }

        if fence.is_some() {
            continue;
        }

        if trimmed.is_empty() {
            emphasis.flush(&mut errors);
            if let Some(state) = table.take()
                && state.lines >= 2
                && !state.has_delimiter
            {
                errors.push(format!(
                    "line {}: table header must be followed by a delimiter row",
                    state.start_line + 1
                ));
            }
            continue;
        }

        let trimmed_end = line.trim_end();
        if trimmed_end.starts_with('|') {
            let cells = split_table_cells(trimmed_end);
            let count = cells.len();
            if let Some(state) = table.as_mut() {
                state.lines += 1;
                if count != state.columns {
                    errors.push(format!(
                        "line {line_number}: table row has {count} columns, expected {}",
                        state.columns
                    ));
                }
                if state.lines == 2 {
                    if cells.iter().all(|cell| is_delimiter_cell(cell)) {
                        state.has_delimiter = true;
                    } else {
                        errors.push(format!(
                            "line {line_number}: table header must be followed by a delimiter row"
                        ));
                    }
                }
            } else {
                table = Some(TableState {
                    columns: count,
                    start_line: line_number,
                    lines: 1,
                    has_delimiter: false,
                });
            }
        } else if let Some(state) = table.take()
            && state.lines >= 2
            && !state.has_delimiter
        {
            errors.push(format!(
                "line {}: table header must be followed by a delimiter row",
                state.start_line + 1
            ));
        }

        if let Some((label, footnote)) = definition_marker(trimmed_end) {
            match references.definitions.entry(label) {
                Entry::Occupied(entry) => errors.push(format!(
                    "line {line_number}: duplicate {} definition '{}'",
                    if footnote { "footnote" } else { "link" },
                    entry.key().trim_start_matches('^')
                )),
                Entry::Vacant(entry) => {
                    entry.insert(Definition {
                        line: line_number,
                        footnote,
                    });
                }
            }
        } else {
            collect_inline_references(trimmed_end, line_number, &mut references);
        }

        if let Some(heading) = heading_marker(line) {
            let rest = &line[heading..];
            if !rest.is_empty() && !rest.starts_with(' ') && !rest.starts_with('\t') {
                errors.push(format!(
                    "line {line_number}: ATX heading needs a space after the # characters"
                ));
            }
            if heading > 6 {
                errors.push(format!(
                    "line {line_number}: ATX heading has more than six # characters"
                ));
            }
            let title = rest.trim();
            if heading == 1 && !title.is_empty() {
                has_title = true;
            }
            if heading <= 6 {
                if let Some(previous) = previous_heading
                    && heading > previous + 1
                {
                    errors.push(format!(
                        "line {line_number}: heading level jumps from {previous} to {heading}"
                    ));
                }
                previous_heading = Some(heading);
                let slug = slugify(title);
                if !slug.is_empty()
                    && let Some(first_line) = seen_headings.insert(slug.clone(), line_number)
                {
                    errors.push(format!(
                        "line {line_number}: duplicate heading anchor '{slug}' (first at line {first_line})"
                    ));
                }
            }
        }

        if line.chars().any(|ch| ch.is_control() && ch != '\t') {
            errors.push(format!("line {line_number}: control character"));
        }

        emphasis.scan(line, line_number);
    }

    if let Some((_, _, opened_at)) = fence {
        errors.push(format!("line {opened_at}: unclosed fenced code block"));
    }
    emphasis.flush(&mut errors);

    if let Some(state) = table
        && state.lines >= 2
        && !state.has_delimiter
    {
        errors.push(format!(
            "line {}: table header must be followed by a delimiter row",
            state.start_line + 1
        ));
    }

    for (label, line) in &references.references {
        if !references.definitions.contains_key(label) {
            errors.push(format!(
                "line {line}: unresolved {} '{}'",
                if label.starts_with('^') {
                    "footnote"
                } else {
                    "reference"
                },
                label.trim_start_matches('^')
            ));
        }
    }
    for (label, definition) in &references.definitions {
        if !references.references.iter().any(|(name, _)| name == label) {
            errors.push(format!(
                "line {}: unused {} definition '{}'",
                definition.line,
                if definition.footnote {
                    "footnote"
                } else {
                    "link"
                },
                label.trim_start_matches('^')
            ));
        }
    }

    if !has_title {
        errors.push("missing level-1 heading (use '# Title')".to_string());
    }

    errors
}

struct TableState {
    columns: usize,
    start_line: usize,
    lines: usize,
    has_delimiter: bool,
}

struct Definition {
    line: usize,
    footnote: bool,
}

#[derive(Default)]
struct ReferenceState {
    definitions: HashMap<String, Definition>,
    references: Vec<(String, usize)>,
}

fn normalize_label(label: &str) -> String {
    label
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase()
}

fn definition_marker(line: &str) -> Option<(String, bool)> {
    if !line.starts_with('[') {
        return None;
    }
    let close = line[1..].find(']')? + 1;
    if !line[close + 1..].starts_with(':') {
        return None;
    }
    let label = normalize_label(&line[1..close]);
    if label.is_empty() {
        return None;
    }
    Some((label.clone(), label.starts_with('^')))
}

fn collect_inline_references(line: &str, line_number: usize, state: &mut ReferenceState) {
    let chars: Vec<char> = line.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        match chars[index] {
            '\\' => {
                index += 2;
                continue;
            }
            '`' => {
                let run = chars[index..].iter().take_while(|ch| **ch == '`').count();
                let mut cursor = index + run;
                let mut closed = None;
                while cursor < chars.len() {
                    if chars[cursor] == '`' {
                        let closing = chars[cursor..].iter().take_while(|ch| **ch == '`').count();
                        if closing == run {
                            closed = Some(cursor + closing);
                            break;
                        }
                        cursor += closing;
                    } else {
                        cursor += 1;
                    }
                }
                if let Some(next) = closed {
                    index = next;
                    continue;
                }
            }
            '[' => {
                if let Some(close) = find_closing(&chars, index + 1, ']') {
                    let text: String = chars[index + 1..close].iter().collect();
                    let after = close + 1;
                    if chars.get(after) == Some(&'(') {
                        if let Some(end) = find_closing(&chars, after + 1, ')') {
                            index = end + 1;
                        } else {
                            index = after + 1;
                        }
                        continue;
                    }
                    if chars.get(after) == Some(&'[')
                        && let Some(close_ref) = find_closing(&chars, after + 1, ']')
                    {
                        let raw: String = chars[after + 1..close_ref].iter().collect();
                        let label = if raw.trim().is_empty() { text } else { raw };
                        let normalized = normalize_label(&label);
                        if !normalized.is_empty() {
                            state.references.push((normalized, line_number));
                        }
                        index = close_ref + 1;
                        continue;
                    }
                    if text.starts_with('^') {
                        let normalized = normalize_label(&text);
                        if normalized.len() > 1 {
                            state.references.push((normalized, line_number));
                        }
                    }
                    index = close + 1;
                    continue;
                }
            }
            _ => {}
        }
        index += 1;
    }
}

fn find_closing(chars: &[char], start: usize, target: char) -> Option<usize> {
    let mut index = start;
    let mut depth = 0usize;
    while index < chars.len() {
        let ch = chars[index];
        if ch == '\\' {
            index += 2;
            continue;
        }
        if ch == target && depth == 0 {
            return Some(index);
        }
        if ch == '[' && target == ']' {
            depth += 1;
        } else if ch == ']' && target == ']' && depth > 0 {
            depth -= 1;
        } else if ch == '(' && target == ')' {
            depth += 1;
        } else if ch == ')' && target == ')' && depth > 0 {
            depth -= 1;
        }
        index += 1;
    }
    None
}

fn split_table_cells(line: &str) -> Vec<String> {
    let mut cells = Vec::new();
    let mut current = String::new();
    let mut escaped = false;
    let mut in_code = false;
    for ch in line.trim().chars() {
        if escaped {
            current.push(ch);
            escaped = false;
        } else if ch == '\\' {
            current.push(ch);
            escaped = true;
        } else if ch == '`' {
            in_code = !in_code;
            current.push(ch);
        } else if ch == '|' && !in_code {
            cells.push(current.trim().to_string());
            current.clear();
        } else {
            current.push(ch);
        }
    }
    cells.push(current.trim().to_string());
    if cells.first().is_some_and(|cell| cell.is_empty()) {
        cells.remove(0);
    }
    if cells.last().is_some_and(|cell| cell.is_empty()) {
        cells.pop();
    }
    cells
}

fn is_delimiter_cell(cell: &str) -> bool {
    let cell = cell.trim();
    let cell = cell.strip_prefix(':').unwrap_or(cell);
    let cell = cell.strip_suffix(':').unwrap_or(cell);
    cell.len() >= 3 && cell.chars().all(|ch| ch == '-')
}

fn front_matter_range(lines: &[&str]) -> Option<(usize, usize)> {
    let first = lines.first()?.trim_start_matches('\u{feff}').trim();
    if first != "---" {
        return None;
    }
    lines
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, line)| matches!(line.trim(), "---" | "..."))
        .map(|(end, _)| (0, end))
}

fn fence_marker(trimmed: &str) -> Option<(char, usize)> {
    let character = trimmed.chars().next()?;
    if character != '`' && character != '~' {
        return None;
    }
    let count = trimmed.chars().take_while(|ch| *ch == character).count();
    (count >= 3).then_some((character, count))
}

fn heading_marker(line: &str) -> Option<usize> {
    if line.starts_with('#') {
        Some(line.chars().take_while(|ch| *ch == '#').count())
    } else {
        None
    }
}

#[derive(Default)]
struct Marker {
    count: usize,
    opened_at: Option<usize>,
}

impl Marker {
    fn toggle(&mut self, line_number: usize) {
        if self.count.is_multiple_of(2) {
            self.opened_at = Some(line_number);
        }
        self.count += 1;
    }

    fn flush(&mut self, label: &str, errors: &mut Vec<String>) {
        if !self.count.is_multiple_of(2) {
            let line = self.opened_at.unwrap_or(1);
            errors.push(format!("line {line}: unclosed {label} marker"));
        }
        *self = Self::default();
    }
}

#[derive(Default)]
struct Emphasis {
    inline: Option<(usize, usize)>,
    italic_star: Marker,
    bold_star: Marker,
    italic_underscore: Marker,
    bold_underscore: Marker,
    strike: Marker,
}

impl Emphasis {
    fn scan(&mut self, line: &str, line_number: usize) {
        let plain = self.strip_code(line, line_number);

        if is_thematic_break(&plain) {
            return;
        }

        let body = strip_list_bullet(&plain);
        let chars: Vec<char> = body.chars().collect();
        let mut index = 0;
        while index < chars.len() {
            let character = chars[index];
            if character == '\\' {
                index += 2;
                continue;
            }
            match character {
                '*' => {
                    let run = run_length(&chars, index, '*');
                    for _ in 0..run / 2 {
                        self.bold_star.toggle(line_number);
                    }
                    if run % 2 == 1 {
                        self.italic_star.toggle(line_number);
                    }
                    index += run;
                }
                '~' => {
                    let run = run_length(&chars, index, '~');
                    for _ in 0..run / 2 {
                        self.strike.toggle(line_number);
                    }
                    index += run;
                }
                '_' => {
                    let run = run_length(&chars, index, '_');
                    let previous = index.checked_sub(1).and_then(|i| chars.get(i)).copied();
                    let next = chars.get(index + run).copied();
                    let intraword = previous.is_some_and(|c| c.is_alphanumeric())
                        && next.is_some_and(|c| c.is_alphanumeric());
                    if !intraword {
                        for _ in 0..run / 2 {
                            self.bold_underscore.toggle(line_number);
                        }
                        if run % 2 == 1 {
                            self.italic_underscore.toggle(line_number);
                        }
                    }
                    index += run;
                }
                _ => index += 1,
            }
        }
    }

    fn strip_code(&mut self, line: &str, line_number: usize) -> String {
        let chars: Vec<char> = line.chars().collect();
        let mut plain = String::new();
        let mut index = 0;
        while index < chars.len() {
            if let Some((run, _)) = self.inline {
                if chars[index] == '`' {
                    let candidate = run_length(&chars, index, '`');
                    if candidate == run {
                        self.inline = None;
                    }
                    index += candidate;
                } else {
                    index += 1;
                }
                continue;
            }
            if chars[index] == '`' {
                let run = run_length(&chars, index, '`');
                self.inline = Some((run, line_number));
                index += run;
                continue;
            }
            plain.push(chars[index]);
            index += 1;
        }
        plain
    }

    fn flush(&mut self, errors: &mut Vec<String>) {
        if let Some((_, opened_at)) = self.inline {
            errors.push(format!("line {opened_at}: unclosed inline code span"));
        }
        self.inline = None;
        self.italic_star.flush("* emphasis", errors);
        self.bold_star.flush("** emphasis", errors);
        self.italic_underscore.flush("_ emphasis", errors);
        self.bold_underscore.flush("__ emphasis", errors);
        self.strike.flush("~~ strikethrough", errors);
    }
}

fn run_length(chars: &[char], start: usize, character: char) -> usize {
    chars[start..]
        .iter()
        .take_while(|ch| **ch == character)
        .count()
}

fn is_thematic_break(line: &str) -> bool {
    let compact: String = line.chars().filter(|ch| !ch.is_whitespace()).collect();
    if compact.len() < 3 {
        return false;
    }
    let Some(first) = compact.chars().next() else {
        return false;
    };
    matches!(first, '*' | '-' | '_') && compact.chars().all(|ch| ch == first)
}

fn strip_list_bullet(line: &str) -> &str {
    let trimmed = line.trim_start();
    if let Some(rest) = trimmed.strip_prefix('*')
        && (rest.is_empty() || rest.starts_with(' ') || rest.starts_with('\t'))
    {
        return rest;
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_unclosed_fence() {
        let errors = validate("# Title\n\n```rust\nfn main() {}\n");
        assert!(errors.iter().any(|error| error.contains("unclosed")));
    }

    #[test]
    fn accepts_valid_markdown() {
        assert!(
            validate(
                "# Title\n\nSome **bold**, *italic* and `code`.\n\n```rust\nfn main() {}\n```\n"
            )
            .is_empty()
        );
    }

    #[test]
    fn detects_missing_space_after_heading_marker() {
        let errors = validate("#Title\n");
        assert!(errors.iter().any(|error| error.contains("space")));
    }

    #[test]
    fn requires_a_title() {
        let errors = validate("## Subtitle\n\nText.\n");
        assert!(errors.iter().any(|error| error.contains("level-1 heading")));
    }

    #[test]
    fn detects_unclosed_inline_code() {
        let errors = validate("# Title\n\nUse `cargo here.\n");
        assert!(errors.iter().any(|error| error.contains("inline code")));
    }

    #[test]
    fn detects_unclosed_emphasis() {
        let errors = validate("# Title\n\nThis is **bold.\n");
        assert!(errors.iter().any(|error| error.contains("emphasis")));
    }

    #[test]
    fn ignores_lists_and_thematic_breaks() {
        let errors = validate("# Title\n\n* one\n* two\n\n---\n");
        assert!(!errors.iter().any(|error| error.contains("emphasis")));
    }

    #[test]
    fn ignores_intraword_underscores() {
        let errors = validate("# Title\n\nUse snake_case_names here.\n");
        assert!(!errors.iter().any(|error| error.contains("emphasis")));
    }

    #[test]
    fn accepts_front_matter() {
        assert!(validate("---\ntitle: x\n---\n\n# Title\n").is_empty());
    }

    #[test]
    fn treats_unclosed_front_matter_as_rule() {
        let errors = validate("---\ntitle: x\n\n# Title\n");
        assert!(!errors.iter().any(|error| error.contains("front matter")));
    }
}
