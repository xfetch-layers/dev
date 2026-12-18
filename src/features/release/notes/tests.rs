use super::*;

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-release-notes-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|time| time.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn extracts_notes_for_a_version() {
    let dir = temp_dir("extract");
    std::fs::write(
        dir.join("CHANGELOG.md"),
        "# Changelog\n\n## [1.1.0] - 2026-12-18\n\n### Added\n\n- new\n\n## [1.0.0] - 2026-12-10\n\n- old\n",
    )
    .expect("write changelog");
    let output = notes(
        &["1.1.0".to_string()],
        Some(dir.to_str().unwrap()),
    )
    .expect("notes result");
    assert_eq!(output.exit_code, 0);
    assert_eq!(output.stdout, "### Added\n\n- new");

    let output = notes(
        &["2.0.0".to_string(), "--json".to_string()],
        Some(dir.to_str().unwrap()),
    )
    .expect("missing result");
    assert_eq!(output.exit_code, 2);
    let value: serde_json::Value = serde_json::from_str(&output.stdout).expect("json");
    assert_eq!(value["found"], false);
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}
