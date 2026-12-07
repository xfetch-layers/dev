pub(super) fn validate(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let mut fence: Option<(char, usize, usize)> = None;

    for (index, line) in text.lines().enumerate() {
        let line_number = index + 1;
        let trimmed = line.trim_start();
        let marker = if trimmed.starts_with("```") {
            Some(('`', trimmed.chars().take_while(|ch| *ch == '`').count()))
        } else if trimmed.starts_with("~~~") {
            Some(('~', trimmed.chars().take_while(|ch| *ch == '~').count()))
        } else {
            None
        };

        if let Some((character, count)) = marker {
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
        }

        if line.chars().any(|ch| ch.is_control() && ch != '\t') {
            errors.push(format!("line {line_number}: control character"));
        }
    }

    if let Some((_, _, opened_at)) = fence {
        errors.push(format!("line {opened_at}: unclosed fenced code block"));
    }

    errors
}

fn heading_marker(line: &str) -> Option<usize> {
    if line.starts_with('#') {
        Some(line.chars().take_while(|ch| *ch == '#').count())
    } else {
        None
    }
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
        assert!(validate("# Title\n\n```rust\nfn main() {}\n```\n").is_empty());
    }

    #[test]
    fn detects_missing_space_after_heading_marker() {
        let errors = validate("#Title\n");
        assert!(errors.iter().any(|error| error.contains("space")));
    }
}
