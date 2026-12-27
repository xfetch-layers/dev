use std::fs;

use super::workspace;

fn temp_dir() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-workspace-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn lists_node_go_and_python_workspace_members() {
    let dir = temp_dir();
    fs::create_dir_all(dir.join("packages/a")).unwrap();
    fs::create_dir_all(dir.join("packages/b")).unwrap();
    fs::create_dir_all(dir.join("goapp")).unwrap();
    fs::create_dir_all(dir.join("pylib")).unwrap();
    fs::write(
        dir.join("package.json"),
        r#"{"workspaces":["packages/*"]}"#,
    )
    .unwrap();
    fs::write(
        dir.join("packages/a/package.json"),
        r#"{"name":"a","version":"1.0.0","dependencies":{"left-pad":"1.0.0"}}"#,
    )
    .unwrap();
    fs::write(
        dir.join("packages/b/package.json"),
        r#"{"name":"b","version":"1.1.0","dependencies":{"left-pad":"2.0.0"}}"#,
    )
    .unwrap();
    fs::write(dir.join("go.work"), "go 1.22\nuse ./goapp\n").unwrap();
    fs::write(
        dir.join("goapp/go.mod"),
        "module example.com/app\ngo 1.22\nrequire golang.org/x/foo v1.0.0\n",
    )
    .unwrap();
    fs::write(
        dir.join("pyproject.toml"),
        "[tool.uv.workspace]\nmembers = [\"pylib\"]\n",
    )
    .unwrap();
    fs::write(
        dir.join("pylib/pyproject.toml"),
        "[project]\nname = \"pylib\"\nversion = \"0.1.0\"\ndependencies = [\"requests>=2\"]\n",
    )
    .unwrap();

    let output = workspace(&["--json".to_string()], Some(dir.to_str().unwrap())).unwrap();
    let value: serde_json::Value = serde_json::from_str(&output.stdout).unwrap();
    assert_eq!(value["is_workspace"], true);
    assert_eq!(value["ecosystems"], serde_json::json!(["node", "go", "python"]));
    let members = value["members"].as_array().unwrap();
    assert_eq!(members.len(), 4);
    assert!(members.iter().any(|member| member["name"] == "a" && member["ecosystem"] == "node"));
    assert!(members.iter().any(|member| member["name"] == "example.com/app" && member["ecosystem"] == "go"));
    assert!(members.iter().any(|member| member["name"] == "pylib" && member["ecosystem"] == "python"));
    let duplicates = value["duplicate_versions"].as_array().unwrap();
    assert_eq!(duplicates[0]["name"], "left-pad");
    assert_eq!(duplicates[0]["versions"], serde_json::json!(["1.0.0", "2.0.0"]));
    let _ = fs::remove_dir_all(&dir);
}
