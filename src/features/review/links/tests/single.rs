use super::super::run;
use super::fixtures::{temp_dir, write};

#[test]
fn accepts_single_file_and_rejects_unsupported_inputs() {
    let dir = temp_dir("single");
    write(&dir, "note.md", "# Note\n\n[missing](missing.md)\n");
    write(&dir, "note.txt", "[missing](missing.md)\n");

    let result = run(
        &[dir.join("note.md").display().to_string(), "--json".to_string()],
        None,
    )
    .expect("run single file");
    assert_eq!(result.exit_code, 2);
    let value: serde_json::Value = serde_json::from_str(&result.stdout).expect("json output");
    assert_eq!(value["files"], 1);
    assert_eq!(value["links"], 1);
    assert_eq!(value["broken"].as_array().map(Vec::len), Some(1));

    let error = run(&[dir.join("note.txt").display().to_string()], None).expect_err("unsupported");
    assert!(error.contains("unsupported file type"));

    let empty = temp_dir("empty");
    let error = run(&[empty.display().to_string()], None).expect_err("empty directory");
    assert!(error.contains("no supported files found"));

    std::fs::remove_dir_all(&dir).expect("remove temp dir");
    std::fs::remove_dir_all(&empty).expect("remove temp dir");
}
