use std::path::Path;

use reviewers::CommentSyntax;

use super::syntax::syntax_for;
use crate::features::project::languages::classify::language_for;
use crate::features::project::languages::language::Language;

pub(super) fn language_allowed(path: &Path, languages: &[Language]) -> bool {
    languages.is_empty()
        || language_for(path).is_some_and(|language| languages.contains(&language))
}

pub(super) fn count_file(path: &Path) -> Option<reviewers::Counts> {
    let metadata = std::fs::metadata(path).ok()?;
    if !metadata.is_file() {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    if bytes[..bytes.len().min(4096)].contains(&0) {
        return None;
    }
    let text = std::str::from_utf8(&bytes).ok()?;
    let syntax = language_for(path)
        .map(syntax_for)
        .unwrap_or(CommentSyntax::NONE);
    Some(reviewers::count(text, syntax))
}
