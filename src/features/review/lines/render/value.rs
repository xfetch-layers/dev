use reviewers::Counts;
use serde_json::{Value, json};

use super::super::options::Options;
use super::super::report::Report;

pub(in crate::features::review::lines) fn value(report: &Report, options: &Options) -> Value {
    let mut value = json!({
        "scanned": report.scanned,
        "count": listed_count(report, options),
        "code": report.totals.code,
        "comments": report.totals.comments,
        "blank": report.totals.blank,
        "lines": report.totals.code + report.totals.comments + report.totals.blank,
        "code_comments": report.totals.code + report.totals.comments,
    });
    if options.summary {
        return value;
    }
    if options.by_dir {
        let count = options.limit.unwrap_or(report.directories.len());
        value["directories"] = json!(
            report
                .directories
                .iter()
                .take(count)
                .map(|dir| {
                    let mut entry = counts_json(dir.counts, &dir.path);
                    entry["files"] = json!(dir.files);
                    entry
                })
                .collect::<Vec<_>>()
        );
    } else {
        let count = options.limit.unwrap_or(report.files.len());
        value["files"] = json!(
            report
                .files
                .iter()
                .take(count)
                .map(|file| counts_json(file.counts, &file.path))
                .collect::<Vec<_>>()
        );
    }
    value
}

fn listed_count(report: &Report, options: &Options) -> usize {
    if options.summary {
        return report.files.len();
    }
    if options.by_dir {
        options
            .limit
            .unwrap_or(report.directories.len())
            .min(report.directories.len())
    } else {
        options.limit.unwrap_or(report.files.len()).min(report.files.len())
    }
}

fn counts_json(counts: Counts, path: &str) -> Value {
    json!({
        "path": path,
        "code": counts.code,
        "comments": counts.comments,
        "blank": counts.blank,
        "lines": counts.code + counts.comments + counts.blank,
        "code_comments": counts.code + counts.comments,
    })
}
