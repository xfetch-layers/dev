use super::*;
use std::path::PathBuf;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-editorconfig-{tag}-{}-{}",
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
fn validates_editorconfig_file() {
    let dir = temp_dir("valid");
    std::fs::write(
        dir.join(".editorconfig"),
        "root = true\n\n[*]\nindent_style = space\nindent_size = 4\n",
    )
    .expect("write .editorconfig");
    let result = editorconfig(&[], Some(dir.to_str().expect("cwd"))).expect("run");
    assert_eq!(result.exit_code, 0);
    assert!(result.stdout.contains("(1 section(s))"), "{}", result.stdout);
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}

#[test]
fn flags_bad_editorconfig_file() {
    let dir = temp_dir("invalid");
    std::fs::write(
        dir.join(".editorconfig"),
        "root = true\n\n[*]\nindent_style = tabs\nend_of_line = mac\n",
    )
    .expect("write .editorconfig");
    let result = editorconfig(&[], Some(dir.to_str().expect("cwd"))).expect("run");
    assert_eq!(result.exit_code, 2);
    assert!(result.stdout.contains("indent_style must be tab or space"));
    assert!(result.stdout.contains("end_of_line must be lf, crlf or cr"));
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}
