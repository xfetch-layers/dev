use super::fixtures::{run, sample_tree};

#[test]
fn details_show_inline_entry_info() {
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
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}
