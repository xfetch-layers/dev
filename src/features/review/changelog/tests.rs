use super::*;

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-changelog-{tag}-{}-{}",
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
fn validates_changelog_and_reports_versions() {
    let dir = temp_dir("valid");
    let path = dir.join("CHANGELOG.md");
    std::fs::write(
        &path,
        "# Changelog\n\n## [Unreleased]\n\n### Added\n\n- item\n\n## [1.0.0] - 2026-12-10\n\n### Fixed\n\n- bug\n",
    )
    .expect("write changelog");

    let result = run(
        &[path.display().to_string(), "--json".to_string()],
        None,
    )
    .expect("run");
    assert_eq!(result.exit_code, 0);
    let value: serde_json::Value = serde_json::from_str(&result.stdout).expect("json");
    assert_eq!(value["valid"], true);
    assert_eq!(value["versions"].as_array().map(Vec::len), Some(2));
    assert_eq!(value["versions"][1]["date"], "2026-12-10");

    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}

#[test]
fn reports_invalid_changelog_sections() {
    let dir = temp_dir("invalid");
    let path = dir.join("CHANGELOG.md");
    std::fs::write(&path, "# Changelog\n\n## [1.0.0]\n\n### Nope\n").expect("write changelog");

    let result = run(&[path.display().to_string()], None).expect("run");
    assert_eq!(result.exit_code, 2);
    assert!(result.stdout.contains("missing a YYYY-MM-DD"));
    assert!(result.stdout.contains("unknown section"));

    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}
