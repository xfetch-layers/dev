use std::fs;

use super::*;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-lines-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn parses_options() {
    let options = parse(&[
        "src".to_string(),
        "--json".to_string(),
        "--limit".to_string(),
        "5".to_string(),
    ])
    .unwrap()
    .unwrap();
    assert_eq!(options.path.as_deref(), Some("src"));
    assert!(!options.all);
    assert!(options.json);
    assert_eq!(options.limit, 5);

    let options = parse(&["--all".to_string()]).unwrap().unwrap();
    assert!(options.all);
    assert!(options.path.is_none());

    let options = parse(&["--limit=9999".to_string()]).unwrap().unwrap();
    assert_eq!(options.limit, MAX_LIMIT);

    assert!(parse(&["a".to_string(), "b".to_string()]).is_err());
    assert!(parse(&["--all".to_string(), "src".to_string()]).is_err());
    assert!(parse(&["--unknown".to_string()]).is_err());
    assert!(parse(&["--limit".to_string()]).is_err());
}

#[test]
fn counts_files_and_skips_binary() {
    let dir = temp_dir("collect");
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(
        dir.join("src/main.rs"),
        "// comment\nfn main() {}\n\n",
    )
    .unwrap();
    fs::write(dir.join("notes.md"), "<!-- c -->\n# Title\n").unwrap();
    fs::write(dir.join("blob.bin"), [0u8, 1, 2, 3]).unwrap();

    let report = collect_dir(&dir, &[]);
    assert_eq!(report.scanned, 3);
    assert_eq!(report.totals.code, 2);
    assert_eq!(report.totals.comments, 2);
    assert_eq!(report.totals.blank, 1);
    assert_eq!(report.files.len(), 2);
    assert_eq!(report.files[0].path, "notes.md");
    assert_eq!(report.files[1].path, "src/main.rs");

    let output = run(
        &["--all".to_string(), "--json".to_string()],
        Some(dir.to_str().unwrap()),
    )
    .expect("lines result");
    assert_eq!(output.exit_code, 0);
    assert!(output.stdout.contains("\"count\": 2"));
    assert!(output.stdout.contains("\"code\": 2"));
    assert!(output.stdout.contains("\"comments\": 2"));
    assert!(output.stdout.contains("\"files\""));

    let summary = super::summary(Some(dir.to_str().unwrap()));
    assert_eq!(summary.code, 2);
    assert_eq!(summary.comments, 2);

    let _ = fs::remove_dir_all(dir);
}

#[test]
fn prints_one_block_per_file() {
    let dir = temp_dir("blocks");
    fs::write(dir.join("main.py"), "# c\nprint('x')\n").unwrap();
    fs::write(dir.join("lib.rs"), "// c\nfn x() {}\n").unwrap();

    let file = dir.join("main.py");
    let output = run(&[file.to_string_lossy().to_string()], Some(dir.to_str().unwrap()))
        .expect("single file result");
    assert_eq!(output.stdout, "main.py\ncode: 1\ncomments: 1");

    let output = run(
        &[dir.to_string_lossy().to_string()],
        Some(dir.to_str().unwrap()),
    )
    .expect("directory result");
    assert_eq!(
        output.stdout,
        "lib.rs\ncode: 1\ncomments: 1\n\nmain.py\ncode: 1\ncomments: 1"
    );

    let output = run(
        &["--all".to_string()],
        Some(dir.to_str().unwrap()),
    )
    .expect("all result");
    assert_eq!(output.stdout, "lib.rs\ncode: 1\ncomments: 1\n\nmain.py\ncode: 1\ncomments: 1");

    let _ = fs::remove_dir_all(dir);
}

#[test]
fn filters_by_language_and_prints_totals() {
    let dir = temp_dir("languages");
    fs::write(dir.join("main.rs"), "// c\nfn main() {}\n").unwrap();
    fs::write(dir.join("main.py"), "# c\nprint('x')\n").unwrap();
    fs::write(dir.join("notes.txt"), "one\ntwo\n").unwrap();

    let output = run(
        &[
            dir.to_string_lossy().to_string(),
            "--language=rust,python".to_string(),
            "--total".to_string(),
        ],
        Some(dir.to_str().unwrap()),
    )
    .expect("filtered result");
    assert_eq!(
        output.stdout,
        "main.py\ncode: 1\ncomments: 1\n\nmain.rs\ncode: 1\ncomments: 1\n\ntotal\ncode: 2\ncomments: 2"
    );

    assert!(parse(&["--language=unknown".to_string()]).is_err());
    assert!(parse(&["--language".to_string()]).is_err());

    let _ = fs::remove_dir_all(dir);
}

#[test]
fn requires_path_or_all() {
    let dir = temp_dir("missing");
    assert!(run(&[], Some(dir.to_str().unwrap())).is_err());
    assert!(run(&["missing.rs".to_string()], Some(dir.to_str().unwrap())).is_err());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn maps_language_comment_syntax() {
    use reviewers::CommentSyntax;
    use crate::features::project::languages::language::Language;

    assert_eq!(
        syntax_for(Language::Rust),
        CommentSyntax::new(&["//"], Some(("/*", "*/"))).nested()
    );
    assert_eq!(syntax_for(Language::Python), CommentSyntax::lines(&["#"]));
    assert_eq!(
        syntax_for(Language::Html),
        CommentSyntax::block("<!--", "-->")
    );
    assert_eq!(syntax_for(Language::Zig), CommentSyntax::lines(&["//"]));
}
