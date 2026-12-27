use reviewers::hygiene::FileReport;
use serde_json::json;

pub(super) fn issues_json(report: &FileReport) -> Vec<serde_json::Value> {
    report
        .issues
        .iter()
        .map(|issue| {
            json!({
                "line": issue.line,
                "kind": issue.kind.as_str(),
                "message": issue.message,
            })
        })
        .collect()
}
