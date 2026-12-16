use super::*;

#[test]
fn rejects_multiple_versions() {
    let args = vec!["1.0.0".to_string(), "2.0.0".to_string()];
    assert!(semver(&args, None).is_err());
}

#[test]
fn shows_help_for_help_args() {
    let result = semver(&["--help".to_string()], None).expect("help");
    assert_eq!(result.exit_code, 0);
    assert!(result.stdout.contains("Usage: xfetch dev release semver"));
}
