use serde_json::{Value, json};

use super::Report;

pub(super) fn text(report: &Report, limit: usize, total: bool) -> String {
    let mut output = report
        .files
        .iter()
        .take(limit)
        .map(|file| {
            format!(
                "{}\ncode: {}\ncomments: {}",
                file.path, file.counts.code, file.counts.comments
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n");
    if output.is_empty() {
        output.push_str("no files counted");
    } else if total {
        output.push_str(&format!(
            "\n\ntotal\ncode: {}\ncomments: {}",
            report.totals.code, report.totals.comments
        ));
    }
    output
}

pub(super) fn value(report: &Report, limit: usize) -> Value {
    let files = report.files.iter().take(limit).collect::<Vec<_>>();
    json!({
        "scanned": report.scanned,
        "count": files.len(),
        "code": report.totals.code,
        "comments": report.totals.comments,
        "blank": report.totals.blank,
        "files": files
            .iter()
            .map(|file| {
                json!({
                    "path": file.path,
                    "code": file.counts.code,
                    "comments": file.counts.comments,
                    "blank": file.counts.blank,
                })
            })
            .collect::<Vec<_>>(),
    })
}
