use super::fixtures::{run, sample_tree};

#[cfg(unix)]
#[test]
fn follows_symlinks_and_reports_cycles_when_requested() {
    let dir = sample_tree();
    std::os::unix::fs::symlink("src", dir.join("link-to-src")).expect("symlink");
    std::os::unix::fs::symlink("..", dir.join("src/loop")).expect("loop");
    let result = run(
        &[
            dir.display().to_string(),
            "--all".to_string(),
            "--json".to_string(),
            "--follow-symlinks".to_string(),
        ],
        None,
    )
    .expect("follow");
    let value: serde_json::Value = serde_json::from_str(&result.stdout).expect("json");
    let tree = value["tree"].as_array().expect("tree");
    let link = tree
        .iter()
        .find(|entry| entry["name"] == "link-to-src")
        .expect("link");
    assert_eq!(link["kind"], "directory");
    assert!(link["children"].as_array().is_some_and(|items| !items.is_empty()));
    assert!(
        value["errors"]
            .as_array()
            .is_some_and(|errors| errors.iter().any(|error| error["message"]
                .as_str()
                .is_some_and(|message| message.contains("cycle"))))
    );
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}

#[cfg(unix)]
#[test]
fn shows_symlinks_without_following_them() {
    let dir = sample_tree();
    std::os::unix::fs::symlink("src", dir.join("link-to-src")).expect("symlink");
    let result = run(
        &[
            dir.display().to_string(),
            "--json".to_string(),
            "--limit".to_string(),
            "100".to_string(),
        ],
        None,
    )
    .expect("run");
    let value: serde_json::Value = serde_json::from_str(&result.stdout).expect("json");
    let tree = value["tree"].as_array().expect("tree");
    let link = tree
        .iter()
        .find(|entry| entry["name"] == "link-to-src")
        .expect("symlink entry");
    assert_eq!(link["kind"], "symlink");
    assert_eq!(link["target"], "src");
    assert!(link.get("children").is_none());
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}
