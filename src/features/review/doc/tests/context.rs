use std::fs;

use reviewers::formats::Diagnostic as ReviewDiagnostic;

use super::super::{Diagnostic, run};
use super::fixtures::temp_file;

fn review_diagnostic(line: usize, message: &str) -> ReviewDiagnostic {
    ReviewDiagnostic {
        line: Some(line),
        message: message.to_string(),
    }
}

#[test]
fn builds_context_with_previous_and_next_lines() {
    let text = "one\ntwo\nthree\nfour\n";
    let diagnostic = Diagnostic::from_review(review_diagnostic(3, "line 3: bad"), text);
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
    let first = Diagnostic::from_review(review_diagnostic(1, "line 1: bad"), text);
    let first_lines: Vec<usize> = first.context.iter().map(|entry| entry.line).collect();
    assert_eq!(first_lines, vec![1, 2]);
    let last = Diagnostic::from_review(review_diagnostic(2, "line 2: bad"), text);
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
