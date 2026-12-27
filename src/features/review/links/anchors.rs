use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use reviewers::detect_format;
use reviewers::formats::links::{anchors, supports_anchors};

use crate::features::util;

pub(super) fn target_anchors<'a>(
    path: &Path,
    cache: &'a mut HashMap<PathBuf, Option<HashSet<String>>>,
) -> Option<&'a HashSet<String>> {
    cache
        .entry(path.to_path_buf())
        .or_insert_with(|| {
            let format = detect_format(path)?;
            if !supports_anchors(format) {
                return None;
            }
            let text = util::read_text(path, util::MAX_FILE_BYTES).ok()?;
            Some(anchors(format, &text))
        })
        .as_ref()
}
