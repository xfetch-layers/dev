use super::fixtures::{run, sample_tree};

#[test]
fn supports_filters_sort_depth_roots_and_size_formats() {
    let dir = sample_tree();
    let json = |args: &[&str]| -> serde_json::Value {
        let mut all = vec![dir.display().to_string()];
        all.extend(args.iter().map(|arg| (*arg).to_string()));
        let result = run(&all, None).expect("run");
        serde_json::from_str(&result.stdout).expect("json")
    };
    let value = json(&["--ext", "rs", "--json"]);
    assert!(value["tree"].to_string().contains("main.rs"));
    assert!(!value["tree"].to_string().contains("a.txt"));

    let value = json(&["--include", "*.rs", "--json"]);
    assert!(value["tree"].to_string().contains("main.rs"));
    assert!(!value["tree"].to_string().contains("b.txt"));

    let value = json(&["--min-size", "6", "--json"]);
    assert!(!value["tree"].to_string().contains("a.txt"));
    assert!(value["tree"].to_string().contains("b.txt"));

    let value = json(&["--exclude", "src", "--all", "--json"]);
    assert!(!value["tree"].to_string().contains("main.rs"));
    assert!(value["tree"].to_string().contains("a.txt"));

    let value = json(&["--max-depth", "1", "--json"]);
    assert_eq!(value["truncated_by"], "depth");
    assert!(value["tree"].to_string().contains("src"));

    let value = json(&["--max-files", "1", "--json"]);
    assert_eq!(value["truncated_by"], "files");

    let value = json(&["--dirs-first", "--json"]);
    let names: Vec<&str> = value["tree"]
        .as_array()
        .expect("tree")
        .iter()
        .filter_map(|entry| entry["name"].as_str())
        .collect();
    assert_eq!(names, vec!["src", "a.txt"]);

    let labeled = run(
        &[
            dir.display().to_string(),
            "--root-label".to_string(),
            "DEMO".to_string(),
            "--size".to_string(),
            "--size-format".to_string(),
            "bytes".to_string(),
        ],
        None,
    )
    .expect("labeled");
    assert!(labeled.stdout.starts_with("DEMO\n"), "{}", labeled.stdout);
    assert!(labeled.stdout.contains("a.txt  (5 B)"), "{}", labeled.stdout);
    assert!(labeled.stdout.contains("src  (19 B)"), "{}", labeled.stdout);

    let no_root = run(
        &[
            dir.display().to_string(),
            "--no-root".to_string(),
            "--dirs-only".to_string(),
        ],
        None,
    )
    .expect("no root");
    assert!(!no_root.stdout.starts_with('\n'), "{}", no_root.stdout);
    assert!(no_root.stdout.starts_with("└── src"), "{}", no_root.stdout);

    let error = run(
        &[
            dir.display().to_string(),
            "--min-size".to_string(),
            "10".to_string(),
            "--max-size".to_string(),
            "5".to_string(),
        ],
        None,
    )
    .expect_err("min exceeds max");
    assert!(error.contains("--min-size exceeds --max-size"));
    for bad in [
        vec!["--sort".to_string(), "bogus".to_string()],
        vec!["--size-format".to_string(), "bogus".to_string()],
        vec!["--max-files".to_string()],
        vec!["--max-depth".to_string(), "nope".to_string()],
        vec!["--min-size".to_string(), "1Q".to_string()],
    ] {
        assert!(run(&bad, None).is_err(), "{bad:?}");
    }
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}
