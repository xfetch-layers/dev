use super::cases::LEAF_HELP_CASES;
use super::run_help;

#[test]
fn leaf_help_commands_are_updated_and_isolated() {
    for (parts, expected) in LEAF_HELP_CASES {
        let mut args = parts.to_vec();
        args.push("--help");
        let result = run_help(&args);
        assert!(
            result.stdout.contains(expected),
            "{parts:?}: {}",
            result.stdout
        );
        assert!(!result.stdout.contains("Features:"), "{parts:?}");
        assert!(!result.stdout.contains("Commands:"), "{parts:?}");
    }
    let doc = run_help(&["review", "doc", "--help"]).stdout;
    assert!(!doc.contains("--schema"), "{doc}");
    let schema = run_help(&["review", "schema", "check", "--help"]).stdout;
    assert!(!schema.contains("--line"), "{schema}");
    let check = run_help(&["release", "check", "--help"]).stdout;
    assert!(!check.contains("semver"), "{check}");
}
