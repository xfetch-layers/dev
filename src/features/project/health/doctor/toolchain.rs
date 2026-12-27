use std::path::Path;

use serde_json::{Value, json};

use crate::features::util;

pub(super) fn collect(root: &Path, warnings: &mut i32) -> Vec<Value> {
    let mut toolchain = Vec::new();
    for pin in util::pinned_toolchain(root) {
        let installed = util::tool_version(&pin.tool);
        let matches = installed
            .as_deref()
            .map(|value| util::version_matches(value, &pin.expected))
            .unwrap_or(false);
        if !matches {
            *warnings += 1;
        }
        toolchain.push(json!({
            "tool": pin.tool,
            "expected": pin.expected,
            "source": pin.source,
            "installed": installed,
            "matches": matches,
        }));
    }
    toolchain
}
