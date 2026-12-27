use super::detect;

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-check-{tag}-{}-{}",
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

#[test]
fn detects_additional_ecosystems() {
    let dir = temp_dir("ecosystems");
    std::fs::write(dir.join("go.mod"), "module demo\n").unwrap();
    std::fs::write(dir.join("Justfile"), "check:\n\tcargo test\n").unwrap();
    std::fs::write(dir.join("Taskfile.yml"), "tasks:\n  check:\n    cmds: []\n").unwrap();
    std::fs::write(dir.join("pom.xml"), "<project/>\n").unwrap();
    std::fs::write(dir.join("CMakeLists.txt"), "project(demo)\n").unwrap();
    std::fs::create_dir_all(dir.join("build")).unwrap();
    std::fs::write(dir.join("build/CMakeCache.txt"), "").unwrap();

    let labels: Vec<String> = detect(&dir).into_iter().map(|entry| entry.label).collect();
    for expected in [
        "gofmt",
        "go vet",
        "go test",
        "just check",
        "task check",
        "mvn test",
        "cmake --build build",
    ] {
        assert!(labels.iter().any(|label| label == expected), "{labels:?}");
    }
    let _ = std::fs::remove_dir_all(dir);
}
