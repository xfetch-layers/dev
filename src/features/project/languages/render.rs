use serde_json::{Value, json};

use super::super::format::human_bytes;
use super::language::Language;
use super::stats::Stat;

pub(super) fn value(
    items: &[(Language, Stat)],
    scanned: usize,
    total_files: u64,
    total_bytes: u64,
    total_lines: u64,
) -> Value {
    json!({
        "scanned": scanned,
        "count": items.len(),
        "total_files": total_files,
        "total_bytes": total_bytes,
        "total_lines": total_lines,
        "languages": items
            .iter()
            .map(|(language, stat)| {
                json!({
                    "name": language.name(),
                    "key": language.key(),
                    "glyph": language.glyph().to_string(),
                    "files": stat.files,
                    "bytes": stat.bytes,
                    "lines": stat.lines,
                    "percent": percent(stat.bytes, total_bytes),
                })
            })
            .collect::<Vec<_>>(),
    })
}

pub(super) fn text(
    items: &[(Language, Stat)],
    scanned: usize,
    total_files: u64,
    total_bytes: u64,
    total_lines: u64,
    glyphs: bool,
) -> String {
    if items.is_empty() {
        return format!("no languages detected ({scanned} files scanned)");
    }
    let name_width = items
        .iter()
        .map(|(language, _)| language.name().chars().count())
        .max()
        .unwrap_or(0);
    let mut output = format!(
        "{} language(s) in {total_files} files  ({}, {total_lines} lines)\n\n",
        items.len(),
        human_bytes(total_bytes),
    );
    for (language, stat) in items {
        let prefix = if glyphs {
            format!("{} ", language.glyph())
        } else {
            String::new()
        };
        output.push_str(&format!(
            "{prefix}{:<width$}  {:>10}  {:>5.1}%  {:>7} files  {:>9} lines\n",
            language.name(),
            human_bytes(stat.bytes),
            percent(stat.bytes, total_bytes),
            stat.files,
            stat.lines,
            width = name_width,
        ));
    }
    let length = output.trim_end().len();
    output.truncate(length);
    output
}

fn percent(part: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        ((part as f64 / total as f64) * 1000.0).round() / 10.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_percentages() {
        assert_eq!(percent(0, 0), 0.0);
        assert_eq!(percent(3, 4), 75.0);
        assert_eq!(percent(1, 3), 33.3);
    }
}
