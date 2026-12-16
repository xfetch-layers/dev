use super::*;

#[test]
fn parses_dockerfile_stages() {
    let dir = std::env::temp_dir().join(format!("xfetch-dev-eco-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("Dockerfile");
    std::fs::write(&path, "FROM rust:1 AS build\nFROM debian\nEXPOSE 8080\nCMD [\"x\"]\n").unwrap();
    let (stages, images, expose, user, has_cmd) = parse_dockerfile(&path);
    assert_eq!(stages, 2);
    assert_eq!(images, vec!["rust:1", "debian"]);
    assert_eq!(expose, vec!["8080"]);
    assert!(user.is_none());
    assert!(has_cmd);
    let _ = std::fs::remove_dir_all(dir);
}
