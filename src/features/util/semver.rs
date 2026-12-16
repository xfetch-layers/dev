pub(crate) fn parse_toml(text: &str) -> Option<toml::Value> {
    toml::from_str(text).ok()
}

pub(crate) fn is_semver(value: &str) -> bool {
    let value = value.trim_start_matches('v');
    let value = value.split('+').next().unwrap_or(value);
    let (core, pre) = match value.split_once('-') {
        Some((core, pre)) => (core, Some(pre)),
        None => (value, None),
    };
    let mut parts = core.split('.');
    let (Some(major), Some(minor), Some(patch)) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    if parts.next().is_some() {
        return false;
    }
    if !(is_number(major) && is_number(minor) && is_number(patch)) {
        return false;
    }
    match pre {
        Some(pre) => {
            !pre.is_empty()
                && pre.split('.').all(|part| {
                    !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                })
        }
        None => true,
    }
}

fn is_number(value: &str) -> bool {
    !value.is_empty() && value.chars().all(|c| c.is_ascii_digit())
}

#[cfg(test)]
mod tests;
