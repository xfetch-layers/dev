use std::fs;

use super::super::run;
use super::fixtures::temp_dir;

#[test]
fn supports_metrics_directory_breakdown_and_summary() {
    let dir = temp_dir("aggregate");
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(dir.join("a.rs"), "// c\nfn a() {}\n").unwrap();
    fs::write(dir.join("src/b.rs"), "// c\n\nfn b() {}\n").unwrap();

    let cwd = dir.to_str().unwrap();
    let metric = run(
        &[
            dir.to_string_lossy().to_string(),
            "--metric".to_string(),
            "code-comments".to_string(),
            "--total".to_string(),
        ],
        Some(cwd),
    )
    .unwrap();
    assert_eq!(
        metric.stdout,
        "a.rs\ncode+comments: 2\n\nsrc/b.rs\ncode+comments: 2\n\ntotal\ncode+comments: 4"
    );

    let by_dir = run(
        &[
            dir.to_string_lossy().to_string(),
            "--by-dir".to_string(),
            "--json".to_string(),
        ],
        Some(cwd),
    )
    .unwrap();
    let value: serde_json::Value = serde_json::from_str(&by_dir.stdout).unwrap();
    assert_eq!(value["code"], 2);
    assert_eq!(value["comments"], 2);
    assert_eq!(value["blank"], 1);
    assert_eq!(value["lines"], 5);
    assert_eq!(value["code_comments"], 4);
    assert_eq!(value["directories"][0]["path"], ".");
    assert_eq!(value["directories"][1]["path"], "src");
    assert_eq!(value["directories"][1]["files"], 1);

    let summary = run(
        &[
            dir.to_string_lossy().to_string(),
            "--summary".to_string(),
        ],
        Some(cwd),
    )
    .unwrap();
    assert_eq!(
        summary.stdout,
        "scanned: 2\nfiles: 2\ncode: 2\ncomments: 2\nblank: 1\nlines: 5\ncode+comments: 4"
    );
    let _ = fs::remove_dir_all(dir);
}
