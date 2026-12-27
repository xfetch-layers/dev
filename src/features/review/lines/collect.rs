use std::path::Path;

use reviewers::Counts;

use super::count::{count_file, language_allowed};
use super::dirs;
use super::help::help;
use super::report::{FileCount, Report};
use crate::features::project::languages::language::Language;
use crate::features::project::walk::{relative_path, walk};
use crate::features::util;

pub(super) fn collect_file(path: &Path, languages: &[Language]) -> Result<Report, String> {
    if !language_allowed(path, languages) {
        return Err(format!(
            "'{}' does not match --language\n\n{}",
            path.display(),
            help()
        ));
    }
    let Some(counts) = count_file(path) else {
        return Err(format!(
            "cannot count '{}': not a readable UTF-8 text file\n\n{}",
            path.display(),
            help()
        ));
    };
    let files = vec![FileCount {
        path: util::file_name(path),
        counts,
    }];
    let directories = dirs::build(&files);
    Ok(Report {
        scanned: 1,
        files,
        directories,
        totals: counts,
    })
}

pub(super) fn collect_dir(root: &Path, languages: &[Language]) -> Report {
    let files = walk(root);
    let scanned = files.len();
    let mut file_counts = Vec::new();
    let mut totals = Counts::default();
    for file in files {
        if !language_allowed(&file, languages) {
            continue;
        }
        let Some(counts) = count_file(&file) else {
            continue;
        };
        totals.add(counts);
        file_counts.push(FileCount {
            path: relative_path(root, &file),
            counts,
        });
    }
    file_counts.sort_by(|left, right| left.path.cmp(&right.path));
    let directories = dirs::build(&file_counts);
    Report {
        scanned,
        files: file_counts,
        directories,
        totals,
    }
}
