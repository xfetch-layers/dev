use super::*;

#[test]
fn scans_a_small_project() {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-frameworks-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp dir");
    std::fs::write(
        dir.join("package.json"),
        r#"{ "dependencies": { "next": "15.0.0", "react": "19.0.0" }, "devDependencies": { "vite": "6.0.0" } }"#,
    )
    .unwrap();
    std::fs::write(dir.join("vite.config.ts"), "export default {}").unwrap();

    let output = frameworks(&[], dir.to_str()).expect("run frameworks");
    assert_eq!(output.exit_code, 0);
    assert!(output.stdout.contains("Next.js"));
    assert!(output.stdout.contains("React"));
    assert!(output.stdout.contains("Vite"));
    assert!(output.stdout.contains("package.json"));

    let primary = frameworks(&["--primary".to_string()], dir.to_str()).unwrap();
    assert!(primary.stdout.starts_with("1 framework(s)"));

    let kinds = frameworks(
        &[
            "--json".to_string(),
            "--kind".to_string(),
            "build".to_string(),
        ],
        dir.to_str(),
    )
    .unwrap();
    let value: serde_json::Value = serde_json::from_str(&kinds.stdout).expect("json output");
    assert_eq!(value["count"], 1);
    assert_eq!(value["frameworks"][0]["name"], "Vite");

    let _ = std::fs::remove_dir_all(dir);
}
