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

#[test]
fn all_streaming_supports_metadata_stats_filters_and_root_options() {
    let dir = sample_tree();
    let result = run(
        &[
            dir.display().to_string(),
            "--all".to_string(),
            "--metadata".to_string(),
            "--stats".to_string(),
            "--exclude".to_string(),
            "target".to_string(),
            "--root-label".to_string(),
            "DEMO".to_string(),
        ],
        None,
    )
    .expect("stream metadata and stats");
    assert_eq!(result.exit_code, 0);
    let output = result.stdout;
    assert!(output.starts_with("DEMO\n├── "), "{output}");
    assert!(!output.contains("target"), "{output}");
    assert!(output.contains("\nstats: 5 file(s), 3 dir(s), 0 symlink(s)"), "{output}");
    assert!(output.contains("\nmetadata:\n  .: len="), "{output}");
    assert!(output.contains("\n  src/main.rs: len=13 readonly="), "{output}");

    let no_root = run(
        &[
            dir.display().to_string(),
            "--all".to_string(),
            "--no-root".to_string(),
            "--exclude".to_string(),
            "target".to_string(),
        ],
        None,
    )
    .expect("stream without root");
    assert!(no_root.stdout.starts_with("├── "), "{}", no_root.stdout);
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}

#[test]
fn details_and_jsonl_show_entry_info_and_stream() {
    let dir = sample_tree();
    let result = run(
        &[
            dir.display().to_string(),
            "--all".to_string(),
            "--details".to_string(),
        ],
        None,
    )
    .expect("details");
    assert_eq!(result.exit_code, 0);
    let output = result.stdout;
    assert!(output.contains(".hidden  (file, 6 B, "), "{output}");
    assert!(output.contains("src  (directory, "), "{output}");
    assert!(output.contains("main.rs  (file, 13 B, "), "{output}");
    assert!(output.contains("Z, rw)"), "{output}");
    assert!(!output.contains("\nmetadata:"), "{output}");

    let sized = run(
        &[
            dir.display().to_string(),
            "--all".to_string(),
            "--details".to_string(),
            "--size".to_string(),
            "--size-format".to_string(),
            "bytes".to_string(),
        ],
        None,
    )
    .expect("details size");
    assert!(
        sized.stdout.contains("src  (directory, 19 B, "),
        "{}",
        sized.stdout
    );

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
