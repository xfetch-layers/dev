use super::is_semver;

#[test]
fn semver_accepts_and_rejects() {
    assert!(is_semver("0.2.0"));
    assert!(is_semver("v1.2.3-rc.1+build"));
    assert!(!is_semver("1.2"));
    assert!(!is_semver("main"));
}
