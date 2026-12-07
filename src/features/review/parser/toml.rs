pub(super) fn validate(text: &str) -> Vec<String> {
    match toml::from_str::<toml::Value>(text) {
        Ok(_) => Vec::new(),
        Err(err) => vec![format!("TOML: {err}")],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_toml() {
        assert!(validate("name = \"dev\"\n").is_empty());
        assert_eq!(validate("name =").len(), 1);
    }
}
