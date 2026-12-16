pub(super) fn file_matches(name_lower: &str, pattern: &str) -> bool {
    name_lower == pattern || name_lower.starts_with(pattern)
}

pub(super) fn dep_matches(dep: &str, pattern: &str) -> bool {
    dep == pattern
        || dep
            .strip_prefix(pattern)
            .is_some_and(|rest| rest.starts_with('/'))
}

pub(super) fn contains_token(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return false;
    }
    for (index, _) in haystack.match_indices(needle) {
        let before = haystack[..index].chars().next_back();
        let after = haystack[index + needle.len()..].chars().next();
        let before_ok = before.is_none_or(|value| !value.is_alphanumeric());
        let after_ok = after.is_none_or(|value| !value.is_alphanumeric());
        if before_ok && after_ok {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests;
