use super::clean_version;

pub(super) fn deps(text: &str) -> Vec<(String, Option<String>)> {
    let mut out = Vec::new();
    for raw in text.lines() {
        let Some(rest) = raw.trim().strip_prefix("gem ") else {
            continue;
        };
        let Some((name, after)) = quoted(rest.trim()) else {
            continue;
        };
        let after = after.trim();
        let after = after.strip_prefix(',').unwrap_or(after).trim();
        let version = quoted(after).and_then(|(version, _)| clean_version(version));
        out.push((name.to_ascii_lowercase(), version));
    }
    out
}

fn quoted(text: &str) -> Option<(&str, &str)> {
    let mut chars = text.chars();
    let quote = chars.next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let rest = &text[quote.len_utf8()..];
    let end = rest.find(quote)?;
    Some((&rest[..end], &rest[end + quote.len_utf8()..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_gemfile() {
        let gemfile = "gem \"rails\", \"~> 7.1\"\ngem 'rspec'\n";
        let deps = deps(gemfile);
        assert!(deps.contains(&("rails".to_string(), Some("7.1".to_string()))));
        assert!(deps.contains(&("rspec".to_string(), None)));
    }
}
