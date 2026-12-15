use serde_json::{Value, json};

use super::detect::Detected;

pub(super) fn value(items: &[Detected], scanned: usize) -> Value {
    json!({
        "scanned": scanned,
        "count": items.len(),
        "scripts": items
            .iter()
            .map(|item| {
                json!({
                    "name": item.name,
                    "path": item.path,
                    "type": item.kind.key(),
                    "interpreter": item.interpreter,
                    "glyph": item.kind.glyph().to_string(),
                })
            })
            .collect::<Vec<_>>(),
    })
}

pub(super) fn text(items: &[Detected], scanned: usize, glyphs: bool) -> String {
    if items.is_empty() {
        return format!("no script files found ({scanned} files scanned)");
    }
    let mut output = format!(
        "{} script file(s) in {scanned} files scanned\n\n",
        items.len()
    );
    for item in items {
        if glyphs {
            output.push_str(&format!(
                "{} {}\n  {}\n",
                item.kind.glyph(),
                item.name,
                item.path
            ));
        } else {
            output.push_str(&format!("{}\n  {}\n", item.name, item.path));
        }
    }
    let length = output.trim_end().len();
    output.truncate(length);
    output
}
