pub(in crate::features::project::frameworks) fn clean_version(value: &str) -> Option<String> {
    let mut rest = value.trim();
    rest = match rest.strip_prefix('[') {
        Some(stripped) => match stripped.find(']') {
            Some(close) => stripped[close + 1..].trim(),
            None => rest,
        },
        None => rest,
    };
    let rest = rest.trim_start_matches(|value: char| {
        value.is_whitespace() || matches!(value, '^' | '~' | '=' | '>' | '<' | '!' | '@')
    });
    if rest.is_empty() {
        None
    } else {
        Some(rest.to_string())
    }
}
