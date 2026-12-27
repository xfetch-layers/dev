use serde_json::Value;

pub(super) fn text(matches: &[Value], scanned: usize) -> String {
    if matches.is_empty() {
        return format!("no TODO/FIXME/HACK/XXX markers ({scanned} files scanned)");
    }
    let mut text = format!("{} marker(s) in {} files\n\n", matches.len(), scanned);
    for item in matches {
        text.push_str(&format!(
            "{}:{}: [{}] {}\n",
            item["file"].as_str().unwrap_or(""),
            item["line"].as_u64().unwrap_or(0),
            item["marker"].as_str().unwrap_or(""),
            item["text"].as_str().unwrap_or("")
        ));
    }
    text.truncate(text.trim_end().len());
    text
}
