use std::fs;

use super::*;

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-scripts-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn detects_extension_and_shebang() {
    let dir = temp_dir("detect");
    fs::write(dir.join("deploy.sh"), "#!/bin/sh\n").unwrap();
    fs::write(dir.join("setup"), "#!/usr/bin/env -S pwsh -NoProfile\n").unwrap();
    fs::write(dir.join("notes.txt"), "hello").unwrap();

    let sh = detect(&dir, &dir.join("deploy.sh")).expect("shell script");
    assert_eq!(sh.kind, ScriptType::Sh);
    assert_eq!(sh.name, "deploy.sh");
    assert_eq!(sh.path, "deploy.sh");

    let ps = detect(&dir, &dir.join("setup")).expect("powershell script");
    assert_eq!(ps.kind, ScriptType::PowerShell);

    assert!(detect(&dir, &dir.join("notes.txt")).is_none());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn parses_interpreters() {
    assert_eq!(interpreter_type("#!/usr/bin/env bash"), Some(ScriptType::Sh));
    assert_eq!(
        interpreter_type("#!/usr/bin/env -S python3 -u"),
        Some(ScriptType::Python)
    );
    assert_eq!(interpreter_type("#!/bin/sh"), Some(ScriptType::Sh));
    assert_eq!(
        interpreter_type("#!/usr/bin/pwsh"),
        Some(ScriptType::PowerShell)
    );
    assert_eq!(interpreter_type("#!/usr/bin/env ruby"), Some(ScriptType::Ruby));
    assert_eq!(interpreter_type("plain text"), None);
}
