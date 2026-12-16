use super::*;

#[test]
fn accepts_valid_changelog() {
    let text = "# Changelog\n\n## [1.0.0] - 2026-12-10\n\n### Added\n\n- thing\n";
    let (versions, errors) = validate(text);
    assert_eq!(versions.len(), 1);
    assert!(errors.is_empty());
}

#[test]
fn rejects_missing_date_and_bad_section() {
    let text = "# Changelog\n\n## [1.0.0]\n\n### Nope\n";
    let (_, errors) = validate(text);
    assert!(errors.iter().any(|error| error.contains("missing a YYYY-MM-DD")));
    assert!(errors.iter().any(|error| error.contains("unknown section")));
}

#[test]
fn allows_unreleased() {
    let text = "# Changelog\n\n## [Unreleased]\n\n### Fixed\n\n- bug\n";
    let (_, errors) = validate(text);
    assert!(errors.is_empty());
}
