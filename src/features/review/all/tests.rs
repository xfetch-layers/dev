use super::*;

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-review-all-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|time| time.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn reports_documents_and_links_with_paths() {
    let dir = temp_dir("text");
    std::fs::write(dir.join("good.md"), "# Good\n").expect("write good");
    std::fs::write(dir.join("bad.md"), "## Bad\n\n[missing](missing.md)\n").expect("write bad");

    let result = run(&[dir.display().to_string()], None).expect("run");
    assert_eq!(result.exit_code, 2);
    assert!(result.stdout.contains("good.md: ok (md)"), "{}", result.stdout);
    assert!(result.stdout.contains("bad.md:"), "{}", result.stdout);
    assert!(result.stdout.contains("missing.md"), "{}", result.stdout);

    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}

#[test]
fn combines_json_reports() {
    let dir = temp_dir("json");
    std::fs::write(dir.join("good.md"), "# Good\n").expect("write good");

    let result = run(
        &[dir.display().to_string(), "--json".to_string()],
        None,
    )
    .expect("run");
    assert_eq!(result.exit_code, 0);
    let value: serde_json::Value = serde_json::from_str(&result.stdout).expect("json");
    assert_eq!(value["valid"], true);
    assert_eq!(value["documents"]["files"], 1);
    assert_eq!(value["links"]["entries"].as_array().map(Vec::len), Some(0));

    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}
