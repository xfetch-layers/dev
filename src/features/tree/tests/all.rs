use super::fixtures::{run, sample_tree};

#[test]
fn all_mode_streams_unlimited_hidden_tree_with_icons_and_languages() {
    let dir = sample_tree();
    let result = run(&[dir.display().to_string(), "--all".to_string()], None).expect("all");
    assert_eq!(result.exit_code, 0);
    let output = result.stdout;
    assert!(output.contains(".hidden"), "{output}");
    assert!(output.contains(".hidden-dir"), "{output}");
    assert!(output.contains("target"), "{output}");
    assert!(output.contains("build"), "{output}");
    assert!(output.contains("main.rs"), "{output}");
    assert!(output.contains('\u{e7a8}'), "{output}");
    assert!(output.contains("├── ") || output.contains("└── "), "{output}");

    let ascii = run(
        &[
            dir.display().to_string(),
            "--all".to_string(),
            "--no-glyphs".to_string(),
        ],
        None,
    )
    .expect("ascii all");
    assert!(ascii.stdout.contains("|-- "), "{}", ascii.stdout);
    assert!(!ascii.stdout.contains('\u{e7a8}'), "{}", ascii.stdout);
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}

#[test]
fn all_json_reports_full_tree_and_language_icons() {
    let dir = sample_tree();
    let result = run(
        &[
            dir.display().to_string(),
            "--all".to_string(),
            "--json".to_string(),
        ],
        None,
    )
    .expect("all json");
    let value: serde_json::Value = serde_json::from_str(&result.stdout).expect("json");
    assert_eq!(value["truncated"], false);
    assert!(value["truncated_by"].is_null());
    let tree = value["tree"].as_array().expect("tree");
    assert!(tree.iter().any(|entry| entry["name"] == ".hidden"));
    assert!(tree.iter().any(|entry| entry["name"] == "target"));
    let src = tree
        .iter()
        .find(|entry| entry["name"] == "src")
        .expect("src");
    let main = src["children"]
        .as_array()
        .expect("children")
        .iter()
        .find(|entry| entry["name"] == "main.rs")
        .expect("main");
    assert_eq!(main["glyph"], "\u{e7a8}");
    assert_eq!(main["language"], "rust");

    let limited = run(
        &[
            dir.display().to_string(),
            "--json".to_string(),
            "--limit=1".to_string(),
        ],
        None,
    )
    .expect("limited");
    let value: serde_json::Value = serde_json::from_str(&limited.stdout).expect("json");
    assert_eq!(value["truncated"], true);
    assert_eq!(value["truncated_by"], "entries");
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}
