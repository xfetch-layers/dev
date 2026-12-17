use super::*;

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-release-versions-{tag}-{}-{}",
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
fn finds_versions_parsed_from_changelog_headings() {
    let dir = temp_dir("mentions");
    let path = dir.join("CHANGELOG.md");
    std::fs::write(
        &path,
        "# Changelog\n\n```\n## [9.9.9] - 2026-12-10\n```\n\n## [1.2.3] - 2026-12-10\n",
    )
    .expect("write changelog");
    assert!(changelog_mentions(&path, "1.2.3"));
    assert!(!changelog_mentions(&path, "9.9.9"));
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}
