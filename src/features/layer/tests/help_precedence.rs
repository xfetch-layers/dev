use super::run_help;

#[test]
fn help_precedence_works_for_leaf_commands() {
    let cases: &[(&[&str], &str)] = &[
        (
            &["project", "doctor", "--help", "--bad"],
            "Usage: xfetch dev project doctor",
        ),
        (
            &["tools", "env", "--help", "--bad"],
            "Usage: xfetch dev tools env",
        ),
        (
            &["release", "check", "--help", "--bad"],
            "Usage: xfetch dev release [check]",
        ),
        (
            &["review", "doc", "--help", "--bad"],
            "Usage: xfetch dev review doc",
        ),
        (
            &["project", "size", "--help", "--bad"],
            "Usage: xfetch dev project size",
        ),
        (
            &["project", "scripts", "--help", "--bad"],
            "Usage: xfetch dev project scripts",
        ),
        (
            &["project", "doctor", "--bad", "--help"],
            "Usage: xfetch dev project doctor",
        ),
        (
            &["review", "doc", "--bad", "--help"],
            "Usage: xfetch dev review doc",
        ),
        (
            &["review", "schema", "check", "--bad", "--help"],
            "Usage: xfetch dev review schema check",
        ),
        (
            &["project", "size", "help"],
            "Usage: xfetch dev project size",
        ),
        (
            &["project", "scripts", "help"],
            "Usage: xfetch dev project scripts",
        ),
        (&["review", "doc", "help"], "Usage: xfetch dev review doc"),
    ];
    for (parts, expected) in cases {
        let result = run_help(parts);
        assert!(result.stdout.contains(expected), "{parts:?}");
    }
}
