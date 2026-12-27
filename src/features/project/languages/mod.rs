mod help;
use help::help;
use std::path::Path;
use crate::features::FeatureResult;
use crate::features::util::project_root;
use crate::features::to_json;
use crate::features::util;

use super::walk::walk;

pub(crate) mod classify;
mod glyphs;
pub(crate) mod language;
mod labels;
mod options;
mod render;
mod stats;

use language::Language;
use options::parse;
use render::{text, value};
use stats::{Stat, collect};

pub(crate) fn icon_for_path(path: &Path) -> Option<(char, &'static str)> {
    let language = classify::language_for(path)?;
    Some((language.glyph(), language.key()))
}

pub(crate) fn languages(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(options) = parse(args)? else {
        return Ok(FeatureResult::ok(help()));
    };

    let root = match &options.path {
        Some(path) => {
            let resolved = util::resolve(cwd, path);
            if !resolved.is_dir() {
                return Err(format!(
                    "'{}' is not a directory\n\n{}",
                    resolved.display(),
                    help()
                ));
            }
            resolved
        }
        None => project_root(cwd)?,
    };
    let files = walk(&root);
    let scanned = files.len();
    let stats = collect(&files);

    let total_files: u64 = stats.values().map(|stat| stat.files).sum();
    let total_bytes: u64 = stats.values().map(|stat| stat.bytes).sum();
    let total_lines: u64 = stats.values().map(|stat| stat.lines).sum();

    let mut items: Vec<(Language, Stat)> = stats.into_iter().collect();
    items.sort_by(|(left_lang, left), (right_lang, right)| {
        right
            .bytes
            .cmp(&left.bytes)
            .then_with(|| right.files.cmp(&left.files))
            .then_with(|| left_lang.key().cmp(right_lang.key()))
    });
    let limit = if options.primary { Some(1) } else { options.limit };
    if let Some(limit) = limit {
        items.truncate(limit);
    }

    let output = if options.json {
        to_json(&value(&items, scanned, total_files, total_bytes, total_lines))?
    } else {
        text(
            &items,
            scanned,
            total_files,
            total_bytes,
            total_lines,
            options.glyphs,
        )
    };
    Ok(FeatureResult::ok(output))
}

#[cfg(test)]
mod tests;
