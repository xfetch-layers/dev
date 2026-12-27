use super::fixtures::{run, sample_tree};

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
