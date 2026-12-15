use serde_json::Value;

use super::clean_version;

pub(super) fn sections(text: &str, sections: &[&str]) -> Vec<(String, Option<String>)> {
    let Ok(value) = serde_json::from_str::<Value>(text) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for section in sections {
        let Some(table) = value.get(section).and_then(Value::as_object) else {
            continue;
        };
        for (name, version) in table {
            out.push((
                name.to_ascii_lowercase(),
                version.as_str().and_then(clean_version),
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_package_json() {
        let package = r#"{
            "dependencies": { "next": "^15.0.0", "react": "19.0.0" },
            "devDependencies": { "typescript": "5.0.0" }
        }"#;
        let deps = sections(package, &["dependencies", "devDependencies"]);
        assert!(deps.contains(&("next".to_string(), Some("15.0.0".to_string()))));
        assert!(deps.contains(&("react".to_string(), Some("19.0.0".to_string()))));
    }
}
