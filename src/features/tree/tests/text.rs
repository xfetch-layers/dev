use super::fixtures::{run, sample_tree};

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
