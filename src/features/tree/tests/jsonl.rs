use super::fixtures::{run, sample_tree};

#[test]
fn details_json_and_jsonl_stream_entry_info() {
    let dir = sample_tree();
    let json = run(
        &[
            dir.display().to_string(),
            "--all".to_string(),
            "--details".to_string(),
            "--json".to_string(),
        ],
        None,
    )
    .expect("details json");
    let value: serde_json::Value = serde_json::from_str(&json.stdout).expect("json");
    assert!(value["metadata"]["len"].is_u64());
    let a = value["tree"]
        .as_array()
        .expect("tree")
        .iter()
        .find(|entry| entry["name"] == "a.txt")
        .expect("a.txt");
    assert_eq!(a["metadata"]["len"], 5);

    let streamed = run(
        &[
            dir.display().to_string(),
            "--all".to_string(),
            "--details".to_string(),
            "--jsonl".to_string(),
        ],
        None,
    )
    .expect("jsonl");
    let lines: Vec<serde_json::Value> = streamed
        .stdout
        .lines()
        .map(|line| serde_json::from_str(line).expect("jsonl line"))
        .collect();
    assert!(lines.len() > 1, "{}", streamed.stdout);
    assert_eq!(lines[0]["record"], "entry");
    assert_eq!(lines[0]["path"], ".hidden");
    let main = lines
        .iter()
        .find(|line| line["record"] == "entry" && line["path"] == "src/main.rs")
        .expect("main.rs record");
    assert_eq!(main["depth"], 2);
    assert_eq!(main["glyph"], "\u{e7a8}");
    assert_eq!(main["language"], "rust");
    assert_eq!(main["metadata"]["len"], 13);
    let summary = lines.last().expect("summary");
    assert_eq!(summary["record"], "summary");
    assert_eq!(summary["truncated"], false);
    assert!(summary["entries"].as_u64().unwrap() > 0);
    assert!(summary["metadata"]["len"].is_u64());

    let sized_jsonl = run(
        &[
            dir.display().to_string(),
            "--all".to_string(),
            "--size".to_string(),
            "--jsonl".to_string(),
        ],
        None,
    )
    .expect("jsonl size");
    let sized_lines: Vec<serde_json::Value> = sized_jsonl
        .stdout
        .lines()
        .map(|line| serde_json::from_str(line).expect("jsonl line"))
        .collect();
    let src = sized_lines
        .iter()
        .find(|line| line["record"] == "entry" && line["path"] == "src")
        .expect("src record");
    assert_eq!(src["size"], 19);

    let error = run(
        &[
            dir.display().to_string(),
            "--json".to_string(),
            "--jsonl".to_string(),
        ],
        None,
    )
    .expect_err("conflicting output modes");
    assert!(error.contains("--json and --jsonl cannot be combined"));
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}
