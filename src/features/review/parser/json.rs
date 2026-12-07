use serde_json::Value;

pub(super) fn validate(text: &str) -> Vec<String> {
    match serde_json::from_str::<Value>(text) {
        Ok(_) => Vec::new(),
        Err(err) => vec![format!("JSON: {err}")],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_json() {
        assert!(validate("{\"a\":1}").is_empty());
        assert_eq!(validate("{").len(), 1);
    }
}
