use super::*;

fn temp_file(tag: &str, extension: &str, body: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-review-{}-{}-{}",
        tag,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).expect("create temp dir");
    let path = dir.join(format!("doc.{extension}"));
    fs::write(&path, body).expect("write document");
    path
}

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
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-review-dir-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(dir.join("nested")).expect("create temp dir");
    fs::write(dir.join("a.md"), "# A\n").expect("write a");
    fs::write(dir.join("nested/b.md"), "# B\n").expect("write b");
    fs::write(dir.join("c.json"), "{}").expect("write c");
    let files = collect_files(&dir, DocFormat::Markdown);
    assert_eq!(files.len(), 2);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn extracts_first_reported_line_number() {
    assert_eq!(error_line("line 7: broken"), Some(7));
    assert_eq!(error_line("JSON: line 2: expected value"), Some(2));
    assert_eq!(
        error_line("line 5: duplicate heading anchor 'x' (first at line 3)"),
        Some(5)
    );
    assert_eq!(error_line("missing level-1 heading (use '# Title')"), None);
}

#[test]
fn builds_context_with_previous_and_next_lines() {
    let text = "one\ntwo\nthree\nfour\n";
    let diagnostic = Diagnostic::from_error("line 3: bad", text);
    assert_eq!(diagnostic.line, Some(3));
    assert_eq!(diagnostic.source.as_deref(), Some("three"));
    let lines: Vec<(usize, &str)> = diagnostic
        .context
        .iter()
        .map(|entry| (entry.line, entry.text.as_str()))
        .collect();
    assert_eq!(lines, vec![(2, "two"), (3, "three"), (4, "four")]);
}

#[test]
fn handles_first_and_last_line_context() {
    let text = "one\ntwo\n";
    let first = Diagnostic::from_error("line 1: bad", text);
    let first_lines: Vec<usize> = first.context.iter().map(|entry| entry.line).collect();
    assert_eq!(first_lines, vec![1, 2]);
    let last = Diagnostic::from_error("line 2: bad", text);
    let last_lines: Vec<usize> = last.context.iter().map(|entry| entry.line).collect();
    assert_eq!(last_lines, vec![1, 2]);
}

#[test]
fn shows_line_context_with_line_flag() {
    let path = temp_file("line-flag", "md", "# Title\n\n```\n");
    let result = run(
        &[path.display().to_string(), "--line".to_string()],
        None,
    )
    .expect("run");
    assert_eq!(result.exit_code, 2);
    assert!(result.stdout.contains("> 3 | ```"), "{}", result.stdout);
    assert!(result.stdout.contains("  2 | "), "{}", result.stdout);
    let _ = fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn adds_diagnostics_to_json_with_line_flag() {
    let path = temp_file("json-line", "md", "# Title\n\n```\n");
    let result = run(
        &[
            path.display().to_string(),
            "--json".to_string(),
            "--line".to_string(),
        ],
        None,
    )
    .expect("run");
    let value: serde_json::Value = serde_json::from_str(&result.stdout).expect("json");
    let diagnostic = &value["diagnostics"][0];
    assert_eq!(diagnostic["line"], 3);
    assert_eq!(diagnostic["source"], "```");
    assert_eq!(diagnostic["context"][0]["line"], 2);
    assert_eq!(diagnostic["context"][1]["line"], 3);
    let _ = fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn all_mode_infers_formats_and_prefixes_paths() {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-review-all-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).expect("create temp dir");
    fs::write(dir.join("good.md"), "# Good\n").expect("write good");
    fs::write(dir.join("bad.json"), "{").expect("write bad");

    let result = run(&[dir.display().to_string(), "--all".to_string()], None).expect("run");
    assert_eq!(result.exit_code, 2);
    assert!(result.stdout.contains("good.md: ok (md)"), "{}", result.stdout);
    assert!(result.stdout.contains("bad.json:"), "{}", result.stdout);

    let result = run(
        &[
            dir.display().to_string(),
            "--all".to_string(),
            "--json".to_string(),
        ],
        None,
    )
    .expect("run json");
    let value: serde_json::Value = serde_json::from_str(&result.stdout).expect("json");
    assert_eq!(value["format"], "all");
    assert_eq!(value["files"], 2);
    let results = value["results"].as_array().expect("results");
    let formats: Vec<&str> = results
        .iter()
        .map(|entry| entry["format"].as_str().unwrap_or(""))
        .collect();
    assert_eq!(formats, ["json", "md"]);
    let _ = fs::remove_dir_all(&dir);
}
