use std::path::{Path, PathBuf};

use crate::features::util;

fn tool_file(name: &str) -> String {
    #[cfg(windows)]
    {
        format!("{name}.exe")
    }
    #[cfg(not(windows))]
    {
        name.to_string()
    }
}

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
    let name = tool_file("demo-tool");
    make_executable(&first.join(&name));
    make_executable(&second.join(&name));
    let found = util::find_in_paths("demo-tool", &[first.clone(), second.clone()]);
    assert_eq!(found.len(), 2);
    assert!(util::find_in_paths("missing-tool", std::slice::from_ref(&first)).is_empty());

    let _ = std::fs::remove_dir_all(first);
    let _ = std::fs::remove_dir_all(second);
}

#[cfg(windows)]
#[test]
fn resolves_windows_command_extensions() {
    let dir = temp_dir("pathext");
    std::fs::write(dir.join("demo-tool.cmd"), b"@echo off\n").expect("write cmd");
    std::fs::write(dir.join("demo-tool"), b"#!/bin/sh\n").expect("write shim");

    let found = util::find_in_paths("demo-tool", std::slice::from_ref(&dir));
    assert_eq!(found, vec![dir.join("demo-tool.cmd")]);

    let _ = std::fs::remove_dir_all(dir);
}
