use super::super::run;
use super::fixtures::{temp_dir, write};

#[test]
fn all_mode_reports_every_link_with_status_and_path() {
    let dir = temp_dir("all");
    write(
        &dir,
        "note.md",
        "# Note\n\n[ok](other.md) [missing](missing.md) [local](#note) [external](https://example.com)\n",
    );
    write(&dir, "other.md", "# Other\n");

    let result = run(
        &[
            dir.join("note.md").display().to_string(),
            "--all".to_string(),
            "--json".to_string(),
        ],
        None,
    )
    .expect("run all");
    assert_eq!(result.exit_code, 2);
    let value: serde_json::Value = serde_json::from_str(&result.stdout).expect("json");
    assert_eq!(value["valid"], false);
    let entries = value["entries"].as_array().expect("entries");
    assert_eq!(entries.len(), 4);
    let statuses: Vec<&str> = entries
        .iter()
        .map(|entry| entry["status"].as_str().unwrap_or(""))
        .collect();
    assert!(statuses.contains(&"ok"));
    assert!(statuses.contains(&"missing file"));
    assert!(statuses.contains(&"external"));
    assert!(entries.iter().all(|entry| entry["file"]
        .as_str()
        .unwrap_or("")
        .ends_with("note.md")));

    let result = run(
        &[dir.join("note.md").display().to_string(), "--all".to_string()],
        None,
    )
    .expect("run all text");
    for line in result.stdout.lines() {
        assert!(line.starts_with(&dir.join("note.md").display().to_string()), "{line}");
    }

    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}
