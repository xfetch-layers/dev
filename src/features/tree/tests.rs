use super::*;
use std::path::{Path, PathBuf};

use crate::features::tree::options::MAX_ENTRIES;

fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    execute(args, cwd)
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-tree-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|time| time.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn write(dir: &Path, name: &str, body: &str) {
    std::fs::write(dir.join(name), body).expect("write fixture");
}

fn sample_tree() -> PathBuf {
    let dir = temp_dir("sample");
    std::fs::create_dir_all(dir.join("src/nested")).expect("create dirs");
    std::fs::create_dir_all(dir.join(".hidden-dir")).expect("create hidden dir");
    std::fs::create_dir_all(dir.join("target")).expect("create target");
    write(&dir, "a.txt", "hello");
    write(&dir, ".hidden", "secret");
    write(&dir, "src/main.rs", "fn main() {}\n");
    write(&dir, "src/nested/b.txt", "nested");
    write(&dir, ".hidden-dir/file", "hidden");
    write(&dir, "target/build", "ignored");
    dir
}

#[test]
fn renders_unicode_tree_by_default() {
    let dir = sample_tree();
    let result = run(&[dir.display().to_string()], None).expect("run");
    assert_eq!(result.exit_code, 0);
    let output = result.stdout;
    assert!(output.starts_with(&dir.display().to_string()), "{output}");
    assert!(output.contains("├── a.txt"), "{output}");
    assert!(output.contains("└── src"), "{output}");
    assert!(output.contains("    ├── main.rs"), "{output}");
    assert!(output.contains("    └── nested"), "{output}");
    assert!(output.contains("        └── b.txt"), "{output}");
    assert!(!output.contains(".hidden"), "{output}");
    assert!(!output.contains("target"), "{output}");
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}

#[test]
fn supports_ascii_hidden_and_dirs_only() {
    let dir = sample_tree();
    let result = run(
        &[
            dir.display().to_string(),
            "--ascii".to_string(),
            "--hidden".to_string(),
        ],
        None,
    )
    .expect("run");
    assert_eq!(result.exit_code, 0);
    let output = result.stdout;
    assert!(output.contains("|-- .hidden"), "{output}");
    assert!(output.contains("|-- .hidden-dir"), "{output}");
    assert!(output.contains("`-- src"), "{output}");
    assert!(!output.contains("├──"), "{output}");
    assert!(!output.contains("target"), "{output}");

    let dirs = run(
        &[
            dir.display().to_string(),
            "--dirs-only".to_string(),
            "--no-glyphs".to_string(),
        ],
        None,
    )
    .expect("run");
    assert_eq!(dirs.exit_code, 0);
    assert!(dirs.stdout.contains("`-- src"), "{}", dirs.stdout);
    assert!(dirs.stdout.contains("`-- nested"), "{}", dirs.stdout);
    assert!(!dirs.stdout.contains("a.txt"), "{}", dirs.stdout);
    assert!(!dirs.stdout.contains("main.rs"), "{}", dirs.stdout);
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}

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

    let clamped = run(
        &[
            dir.display().to_string(),
            format!("--limit={}", MAX_ENTRIES + 10),
            "--json".to_string(),
        ],
        None,
    )
    .expect("run clamped");
    let value: serde_json::Value = serde_json::from_str(&clamped.stdout).expect("json");
    assert!(value["entries"].as_u64().unwrap() <= MAX_ENTRIES as u64);
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}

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

#[test]
fn uses_cwd_when_path_is_omitted_and_validates_arguments() {
    let dir = sample_tree();
    let cwd = dir.to_str().expect("cwd");
    let result = run(&["--dirs-only".to_string()], Some(cwd)).expect("run default");
    assert_eq!(result.exit_code, 0);
    assert!(result.stdout.starts_with(&dir.display().to_string()));

    let file = dir.join("a.txt");
    let error = run(&[file.display().to_string()], None).expect_err("file is not a dir");
    assert!(error.contains("is not a directory"));

    let missing = dir.join("missing");
    let error = run(&[missing.display().to_string()], None).expect_err("missing path");
    assert!(error.contains("is not a directory"));

    let error = run(&["--bogus".to_string()], None).expect_err("unknown flag");
    assert!(error.contains("unknown argument"));
    let error = run(
        &[
            dir.display().to_string(),
            dir.display().to_string(),
        ],
        None,
    )
    .expect_err("two paths");
    assert!(error.contains("only one path"));
    let error = run(&["--limit".to_string()], None).expect_err("missing limit value");
    assert!(error.contains("--limit needs a value"));
    let error = run(&["--limit=nope".to_string()], None).expect_err("bad limit");
    assert!(error.contains("invalid --limit"));

    let help = run(&["--help".to_string()], None).expect("help");
    assert_eq!(help.exit_code, 0);
    assert!(help.stdout.contains("Usage: xfetch dev tree"));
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
