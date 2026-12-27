use super::fixtures::{run, sample_tree};

#[test]
fn supports_metadata_and_stats_in_text_and_json() {
    let dir = sample_tree();
    let result = run(
        &[
            dir.display().to_string(),
            "--metadata".to_string(),
            "--stats".to_string(),
            "--json".to_string(),
        ],
        None,
    )
    .expect("run json");
    let value: serde_json::Value = serde_json::from_str(&result.stdout).expect("json");
    assert!(value["metadata"]["modified"].is_u64() || value["metadata"]["modified"].is_null());
    assert!(value["metadata"]["len"].is_u64());
    let src = value["tree"]
        .as_array()
        .expect("tree")
        .iter()
        .find(|entry| entry["name"] == "src")
        .expect("src");
    assert!(src["metadata"]["readonly"].is_boolean());
    assert_eq!(value["stats"]["files"], 3);
    assert_eq!(value["stats"]["directories"], 2);
    assert_eq!(value["stats"]["symlinks"], 0);
    assert!(value["stats"]["bytes"].is_null());

    let text = run(
        &[
            dir.display().to_string(),
            "--metadata".to_string(),
            "--stats".to_string(),
        ],
        None,
    )
    .expect("run text");
    assert!(text.stdout.contains("stats: 3 file(s), 2 dir(s), 0 symlink(s)"));
    assert!(text.stdout.contains("\nmetadata:"));
    assert!(text.stdout.contains("\n  .: len="));
    assert!(text.stdout.contains("\n  a.txt: len=5 readonly="));
    assert!(text.stdout.contains("\n  src: len="));
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}
