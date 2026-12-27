use serde_json::{Value, json};

use super::model::PortEntry;

pub(super) fn value(entries: &[PortEntry]) -> Value {
    json!({
        "ports": entries.iter().map(|entry| json!({
            "source": entry.source,
            "kind": entry.kind,
            "service": entry.service,
            "port": entry.port,
        })).collect::<Vec<_>>()
    })
}

pub(super) fn text(entries: &[PortEntry]) -> String {
    if entries.is_empty() {
        return "no exposed or published ports found".to_string();
    }
    let mut output = String::new();
    for entry in entries {
        let service = entry
            .service
            .as_deref()
            .map(|name| format!(" ({name})"))
            .unwrap_or_default();
        output.push_str(&format!("{}: {}{service}\n", entry.source, entry.port));
    }
    output.trim_end().to_string()
}
