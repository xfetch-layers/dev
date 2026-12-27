use reviewers::Counts;

use super::super::metric::Metric;
use super::super::options::Options;
use super::super::report::Report;

pub(in crate::features::review::lines) fn text(report: &Report, options: &Options) -> String {
    if options.summary {
        return summary(report);
    }
    let mut output = if options.by_dir {
        directory_blocks(report, options)
    } else {
        file_blocks(report, options)
    };
    if output.is_empty() {
        output.push_str("no files counted");
    } else if options.total {
        output.push_str("\n\ntotal\n");
        output.push_str(&metric_lines(report.totals, options.metric));
    }
    output
}

fn file_blocks(report: &Report, options: &Options) -> String {
    let count = options.limit.unwrap_or(report.files.len());
    report
        .files
        .iter()
        .take(count)
        .map(|file| block(&file.path, None, file.counts, options.metric))
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn directory_blocks(report: &Report, options: &Options) -> String {
    let count = options.limit.unwrap_or(report.directories.len());
    report
        .directories
        .iter()
        .take(count)
        .map(|dir| block(&dir.path, Some(dir.files), dir.counts, options.metric))
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn block(path: &str, files: Option<usize>, counts: Counts, metric: Metric) -> String {
    let mut block = path.to_string();
    if let Some(files) = files {
        block.push_str(&format!("\nfiles: {files}"));
    }
    block.push('\n');
    block.push_str(&metric_lines(counts, metric));
    block
}

fn metric_lines(counts: Counts, metric: Metric) -> String {
    match metric {
        Metric::Default => format!("code: {}\ncomments: {}", counts.code, counts.comments),
        Metric::Code => format!("code: {}", counts.code),
        Metric::CodeComments => format!("code+comments: {}", counts.code + counts.comments),
        Metric::Blank => format!("blank: {}", counts.blank),
        Metric::All => format!("lines: {}", counts.code + counts.comments + counts.blank),
    }
}

fn summary(report: &Report) -> String {
    let totals = report.totals;
    format!(
        "scanned: {}\nfiles: {}\ncode: {}\ncomments: {}\nblank: {}\nlines: {}\ncode+comments: {}",
        report.scanned,
        report.files.len(),
        totals.code,
        totals.comments,
        totals.blank,
        totals.code + totals.comments + totals.blank,
        totals.code + totals.comments
    )
}
