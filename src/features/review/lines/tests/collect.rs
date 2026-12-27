use std::fs;

use super::super::collect::collect_dir;
use super::super::{run, summary};
use super::fixtures::temp_dir;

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

    let summary = summary(Some(dir.to_str().unwrap()));
    assert_eq!(summary.code, 2);
    assert_eq!(summary.comments, 2);

    let _ = fs::remove_dir_all(dir);
}
