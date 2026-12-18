use super::*;

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-review-manifest-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|time| time.as_nanos())
            .unwrap_or(0)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn validates_cargo_and_npm_manifests() {
    let dir = temp_dir("valid");
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = \"1.2.3\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("package.json"),
        r#"{"name":"demo","version":"1.2.3"}"#,
    )
    .unwrap();
    let result = run(&["--json".to_string()], Some(dir.to_str().unwrap())).expect("run");
    assert_eq!(result.exit_code, 0);
    let value: serde_json::Value = serde_json::from_str(&result.stdout).expect("json");
    assert_eq!(value["valid"], true);
    assert_eq!(value["manifests"].as_array().map(Vec::len), Some(2));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn reports_invalid_manifests() {
    let dir = temp_dir("invalid");
    let path = dir.join("Cargo.toml");
    std::fs::write(
        &path,
        "[package]\nname = \"demo\"\nversion = \"nope\"\n",
    )
    .unwrap();
    let result = run(&[path.display().to_string()], None).expect("run");
    assert_eq!(result.exit_code, 2);
    assert!(result.stdout.contains("not valid semver"));
    let _ = std::fs::remove_dir_all(dir);
}
