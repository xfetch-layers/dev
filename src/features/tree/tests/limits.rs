use super::fixtures::{run, sample_tree};

#[test]
fn supports_json_limit_and_size() {
    let dir = sample_tree();
    let result = run(
        &[
            dir.display().to_string(),
            "--json".to_string(),
            "--size".to_string(),
        ],
        None,
    )
    .expect("run");
    assert_eq!(result.exit_code, 0);
    let value: serde_json::Value = serde_json::from_str(&result.stdout).expect("json");
    assert_eq!(value["path"], dir.display().to_string());
    assert_eq!(value["truncated"], false);
    assert!(value["entries"].as_u64().unwrap() >= 5);
    let tree = value["tree"].as_array().expect("tree array");
    let names: Vec<&str> = tree
        .iter()
        .filter_map(|entry| entry["name"].as_str())
        .collect();
    assert_eq!(names, vec!["a.txt", "src"]);
    assert_eq!(tree[0]["path"], "a.txt");
    assert_eq!(tree[0]["kind"], "file");
    assert_eq!(tree[0]["size"], 5);
    assert_eq!(tree[1]["kind"], "directory");
    assert_eq!(tree[1]["size"], 19);
    assert_eq!(tree[1]["children"][0]["path"], "src/main.rs");
    assert!(tree[1]["children"][0]["size"].is_u64());
    assert_eq!(value["errors"], serde_json::json!([]));

    let limited = run(
        &[
            dir.display().to_string(),
            "--limit=1".to_string(),
            "--json".to_string(),
        ],
        None,
    )
    .expect("run limited");
    let value: serde_json::Value = serde_json::from_str(&limited.stdout).expect("json");
    assert_eq!(value["entries"], 1);
    assert_eq!(value["truncated"], true);
    assert_eq!(value["tree"].as_array().map(Vec::len), Some(1));

    let high = run(
        &[
            dir.display().to_string(),
            "--limit=2000".to_string(),
            "--json".to_string(),
        ],
        None,
    )
    .expect("run high limit");
    let value: serde_json::Value = serde_json::from_str(&high.stdout).expect("json");
    assert!(value["entries"].as_u64().unwrap() >= 5);
    assert_eq!(value["truncated"], false);
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}
