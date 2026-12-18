pub(crate) fn parse_toml(text: &str) -> Option<toml::Value> {
    toml::from_str(text).ok()
}

pub(crate) fn is_semver(value: &str) -> bool {
    reviewers::semver::is_valid(value)
}

#[cfg(test)]
mod tests;
