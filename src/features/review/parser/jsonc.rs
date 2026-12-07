use std::io::Read;

use json_comments::StripComments;

use super::json;

pub(super) fn validate(text: &str) -> Vec<String> {
    let mut stripped = String::new();
    if let Err(err) = StripComments::new(text.as_bytes()).read_to_string(&mut stripped) {
        return vec![format!("JSONC: {err}")];
    }
    json::validate(&stripped)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_jsonc() {
        assert!(validate("{\n  // comment\n  \"a\": 1\n}").is_empty());
    }
}
