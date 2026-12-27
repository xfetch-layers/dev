use std::fs;

use reviewers::formats::DocFormat;

use super::super::{collect_files, validate_file};
use super::fixtures::{temp_dir, temp_file};

#[test]
fn validates_a_json_document() {
    let path = temp_file("json", "json", "{\"a\":1}");
    let report = validate_file(&path, DocFormat::Json).expect("report");
    assert!(report.errors.is_empty());
    let _ = fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn reports_invalid_json() {
    let path = temp_file("bad-json", "json", "{");
    let report = validate_file(&path, DocFormat::Json).expect("report");
    assert!(!report.errors.is_empty());
    let _ = fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn reports_unclosed_markdown_fence() {
    let path = temp_file("markdown", "md", "# Title\n\n```\n");
    let report = validate_file(&path, DocFormat::Markdown).expect("report");
    assert!(report.errors.iter().any(|error| error.contains("unclosed")));
    let _ = fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn reports_markdown_without_title() {
    let path = temp_file("no-title", "md", "## Subtitle\n\nText.\n");
    let report = validate_file(&path, DocFormat::Markdown).expect("report");
    assert!(
        report
            .errors
            .iter()
            .any(|error| error.contains("level-1 heading"))
    );
    let _ = fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn collects_directory_files_by_format() {
    let dir = temp_dir("dir");
    fs::create_dir_all(dir.join("nested")).expect("create temp dir");
    fs::write(dir.join("a.md"), "# A\n").expect("write a");
    fs::write(dir.join("nested/b.md"), "# B\n").expect("write b");
    fs::write(dir.join("c.json"), "{}").expect("write c");
    let files = collect_files(&dir, DocFormat::Markdown);
    assert_eq!(files.len(), 2);
    let _ = fs::remove_dir_all(&dir);
}
