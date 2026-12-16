use super::*;

#[test]
fn parses_cargo() {
    let cargo = r#"
        [dependencies]
        axum = "0.8"
        tauri = { version = "2.0", features = ["devtools"] }
    "#;
    let deps = deps(cargo);
    assert!(deps.contains(&("axum".to_string(), Some("0.8".to_string()))));
    assert!(deps.contains(&("tauri".to_string(), Some("2.0".to_string()))));
}
