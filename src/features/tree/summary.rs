use dirrs::{Entry, Metadata, ScanError, Stats};

use super::time::timestamp_text;

pub(super) fn append_stats(output: &mut String, stats: &Stats) {
    output.push_str(&format!(
        "\nstats: {} file(s), {} dir(s), {} symlink(s)",
        stats.files, stats.directories, stats.symlinks
    ));
    if let Some(bytes) = stats.bytes {
        output.push_str(&format!(", {bytes} byte(s)"));
    }
}

pub(super) fn append_metadata(output: &mut String, root: Option<&Metadata>, lines: &[String]) {
    output.push_str("\nmetadata:");
    if let Some(metadata) = root {
        output.push_str(&format!("\n  .: {}", metadata_text(metadata)));
    }
    for line in lines {
        output.push_str("\n  ");
        output.push_str(line);
    }
}

pub(super) fn append_errors(output: &mut String, errors: &[ScanError]) {
    if errors.is_empty() {
        return;
    }
    output.push_str("\nerrors:");
    for error in errors {
        output.push_str(&format!(
            "\n  {}: {}",
            error.path.display(),
            error.message
        ));
    }
}

pub(super) fn metadata_lines(entries: &[Entry]) -> Vec<String> {
    let mut lines = Vec::new();
    for entry in entries {
        if let Some(metadata) = &entry.metadata {
            lines.push(format!(
                "{}: {}",
                entry.relative,
                metadata_text(metadata)
            ));
        }
        lines.extend(metadata_lines(&entry.children));
    }
    lines
}

pub(super) fn metadata_text(metadata: &Metadata) -> String {
    format!(
        "len={} readonly={} modified={} accessed={} created={}",
        metadata.len,
        metadata.readonly,
        timestamp_text(metadata.modified),
        timestamp_text(metadata.accessed),
        timestamp_text(metadata.created),
    )
}
