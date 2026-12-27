use std::fs;

use super::compose;

#[test]
fn parses_compose_port_lists() {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-ports-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("compose.yaml"),
        "services:\n  web:\n    image: nginx\n    ports:\n      - \"8080:80\"\n      - target: 5432\n  db:\n    ports:\n      - 127.0.0.1:3306:3306\n",
    )
    .unwrap();
    let entries = compose::collect(&dir);
    let ports: Vec<&str> = entries.iter().map(|entry| entry.port.as_str()).collect();
    assert_eq!(ports, vec!["8080:80", "5432", "127.0.0.1:3306:3306"]);
    assert_eq!(entries[0].service.as_deref(), Some("web"));
    assert_eq!(entries[2].service.as_deref(), Some("db"));
    let _ = fs::remove_dir_all(&dir);
}
