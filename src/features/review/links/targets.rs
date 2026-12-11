pub(super) fn is_external(target: &str) -> bool {
    let lower = target.to_ascii_lowercase();
    lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("mailto:")
        || lower.starts_with("tel:")
        || lower.starts_with("ftp:")
        || lower.starts_with("//")
        || lower.starts_with("data:")
}

pub(super) fn split_anchor(target: &str) -> (String, Option<String>) {
    match target.split_once('#') {
        Some((path, anchor)) => {
            let anchor = anchor.split('?').next().unwrap_or(anchor).to_string();
            (path.split('?').next().unwrap_or(path).to_string(), Some(anchor))
        }
        None => (target.split('?').next().unwrap_or(target).to_string(), None),
    }
}

pub(super) fn extract_targets(line: &str) -> Vec<String> {
    let mut targets = Vec::new();
    let trimmed = line.trim_start();
    if trimmed.starts_with('[')
        && let Some((_, target)) = trimmed.split_once("]: ")
    {
        let target = target.trim().trim_matches(|c| c == '<' || c == '>');
        if !target.is_empty() {
            targets.push(target.to_string());
        }
    }
    let mut rest = line;
    while let Some(index) = rest.find("](") {
        let after = &rest[index + 2..];
        let (target, consumed) = if let Some(stripped) = after.strip_prefix('<') {
            match stripped.find('>') {
                Some(end) => (stripped[..end].to_string(), end + 2),
                None => break,
            }
        } else {
            match after.find(')') {
                Some(end) => (after[..end].to_string(), end + 1),
                None => break,
            }
        };
        let target = target.trim();
        if !target.is_empty() {
            targets.push(target.to_string());
        }
        rest = &after[consumed.min(after.len())..];
    }
    targets
}

pub(super) fn strip_fences(text: &str) -> impl Iterator<Item = String> + '_ {
    let mut in_fence = false;
    text.lines().map(move |line| {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            return String::new();
        }
        if in_fence {
            String::new()
        } else {
            line.to_string()
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_inline_and_reference_targets() {
        assert_eq!(extract_targets("see [x](doc.md)"), vec!["doc.md"]);
        assert_eq!(extract_targets("[id]: other.md"), vec!["other.md"]);
        assert_eq!(extract_targets("[x](<my file.md>)"), vec!["my file.md"]);
    }
}
