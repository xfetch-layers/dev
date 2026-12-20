use super::*;

#[test]
fn ignores_versions_from_failed_commands() {
    assert_eq!(
        version_from_output(false, "", "The operation couldn’t be completed."),
        None
    );
    assert_eq!(version_from_output(false, "partial", ""), None);
}

#[test]
fn prefers_stdout_and_falls_back_to_stderr() {
    assert_eq!(
        version_from_output(true, "tool 1.2.3\nextra\n", "warning").as_deref(),
        Some("tool 1.2.3")
    );
    assert_eq!(
        version_from_output(true, "\n", "  openjdk 21.0.1  \n").as_deref(),
        Some("openjdk 21.0.1")
    );
    assert_eq!(version_from_output(true, "  \n", ""), None);
}

#[test]
fn python3_falls_back_to_python_on_windows() {
    let names = candidates("python3");
    if cfg!(windows) {
        assert_eq!(names, ["python3", "python", "py"]);
    } else {
        assert_eq!(names, ["python3"]);
    }
    assert_eq!(candidates("rustc"), ["rustc"]);
}
