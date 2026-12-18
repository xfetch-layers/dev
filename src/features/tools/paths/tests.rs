use super::*;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-tools-paths-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|time| time.as_nanos())
            .unwrap_or(0)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn make_executable(path: &Path) {
    std::fs::write(path, b"#!/bin/sh\n").expect("write file");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = std::fs::metadata(path).expect("metadata").permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(path, permissions).expect("chmod");
    }
}

#[test]
fn finds_tool_paths_and_flags_duplicates() {
    let first = temp_dir("first");
    let second = temp_dir("second");
    make_executable(&first.join("demo-tool"));
    make_executable(&second.join("demo-tool"));
    let found = find_in_paths("demo-tool", &[first.clone(), second.clone()]);
    assert_eq!(found.len(), 2);
    assert!(find_in_paths("missing-tool", std::slice::from_ref(&first)).is_empty());

    let _ = std::fs::remove_dir_all(first);
    let _ = std::fs::remove_dir_all(second);
}
