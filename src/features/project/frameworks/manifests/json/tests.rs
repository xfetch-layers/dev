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
