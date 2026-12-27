use crate::features::layer::resolve_command;

#[test]
fn top_level_dispatch_help_and_precedence() {
    let strings =
        |parts: &[&str]| -> Vec<String> { parts.iter().map(|part| (*part).to_string()).collect() };
    assert!(resolve_command(&[]).expect("empty").is_none());
    assert!(
        resolve_command(&strings(&["--help"]))
            .expect("help")
            .is_none()
    );
    assert!(
        resolve_command(&strings(&["help"]))
            .expect("help")
            .is_none()
    );
    assert!(
        resolve_command(&strings(&["--json", "--help"]))
            .expect("help")
            .is_none()
    );
    assert!(
        resolve_command(&strings(&["bogus", "--help"]))
            .expect("unknown with help")
            .is_none()
    );
    assert!(resolve_command(&strings(&["bogus"])).is_err());
    let feature = resolve_command(&strings(&["review"]))
        .expect("feature")
        .expect("known feature");
    assert_eq!(feature.name(), "review");
    assert!(
        resolve_command(&strings(&["review", "--help"]))
            .expect("feature help")
            .is_some()
    );
}
