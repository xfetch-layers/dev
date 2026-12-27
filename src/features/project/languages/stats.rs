use std::collections::BTreeMap;
use std::path::PathBuf;

use super::classify::language_for;
use super::language::Language;

#[derive(Debug, Default)]
pub(super) struct Stat {
    pub(super) files: u64,
    pub(super) bytes: u64,
    pub(super) lines: u64,
}

pub(super) fn collect(files: &[PathBuf]) -> BTreeMap<Language, Stat> {
    let mut stats: BTreeMap<Language, Stat> = BTreeMap::new();
    for file in files {
        let Some(language) = language_for(file) else {
            continue;
        };
        let Ok(metadata) = std::fs::metadata(file) else {
            continue;
        };
        let size = metadata.len();
        let entry = stats.entry(language).or_default();
        entry.files += 1;
        entry.bytes += size;
        if size > 0 {
            let Ok(bytes) = std::fs::read(file) else {
                continue;
            };
            if !bytes[..bytes.len().min(4096)].contains(&0) {
                entry.lines += count_lines(&bytes);
            }
        }
    }
    stats
}

fn count_lines(bytes: &[u8]) -> u64 {
    if bytes.is_empty() {
        return 0;
    }
    let newlines = bytes.iter().filter(|byte| **byte == b'\n').count() as u64;
    if bytes.last() == Some(&b'\n') {
        newlines
    } else {
        newlines + 1
    }
}

#[cfg(test)]
mod tests;
