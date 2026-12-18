use super::*;
use std::path::PathBuf;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-hygiene-{tag}-{}-{}",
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
fn accepts_clean_file() {
    let dir = temp_dir("clean");
    let file = dir.join("clean.txt");
    std::fs::write(&file, "line one\nline two\n").expect("write");
    let result = run(&[file.display().to_string()], None).expect("run");
    assert_eq!(result.exit_code, 0);
    assert!(result.stdout.starts_with("ok:"));
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}

#[test]
fn reports_issues_in_single_file_json() {
    let dir = temp_dir("invalid");
    let file = dir.join("bad.txt");
    std::fs::write(&file, "\u{feff}trailing \r\nlong line without newline").expect("write");
    let result = run(
        &[
            file.display().to_string(),
            "--max-line=10".to_string(),
            "--json".to_string(),
        ],
        None,
    )
    .expect("run");
    assert_eq!(result.exit_code, 2);
    let value: serde_json::Value = serde_json::from_str(&result.stdout).expect("json");
    assert_eq!(value["valid"], false);
    assert_eq!(value["max_line"], 10);
    let issues = value["issues"].as_array().expect("issues");
    let kinds: Vec<&str> = issues
        .iter()
        .filter_map(|issue| issue["kind"].as_str())
        .collect();
    assert!(kinds.contains(&"bom"), "{kinds:?}");
    assert!(kinds.contains(&"crlf"), "{kinds:?}");
    assert!(kinds.contains(&"trailing-whitespace"), "{kinds:?}");
    assert!(kinds.contains(&"long-line"), "{kinds:?}");
    assert!(kinds.contains(&"missing-final-newline"), "{kinds:?}");
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}

#[test]
fn reports_directory_summary_and_skips_binary() {
    let dir = temp_dir("dir");
    std::fs::write(dir.join("good.txt"), "ok\n").expect("write good");
    std::fs::write(dir.join("bad.txt"), "trailing \n").expect("write bad");
    std::fs::write(dir.join("binary.bin"), [0u8, 1, 2]).expect("write binary");
    let result = run(&[dir.display().to_string(), "--json".to_string()], None).expect("run");
    assert_eq!(result.exit_code, 2);
    let value: serde_json::Value = serde_json::from_str(&result.stdout).expect("json");
    assert_eq!(value["files"], 2);
    assert_eq!(value["invalid"], 1);
    assert_eq!(value["issues"], 1);
    let results = value["results"].as_array().expect("results");
    assert_eq!(results.len(), 1);
    assert_eq!(results[0]["issues"][0]["kind"], "trailing-whitespace");
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}

#[test]
fn rejects_bad_options() {
    let dir = temp_dir("errors");
    assert!(run(&["--max-line=0".to_string()], None).is_err());
    assert!(run(&["--max-line".to_string()], None).is_err());
    assert!(run(&["--bogus".to_string()], None).is_err());
    assert!(run(&[dir.join("missing").display().to_string()], None).is_err());
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}
