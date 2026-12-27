use std::path::Path;

use super::model::PortEntry;
use super::yaml::strip_comment;

const FILES: &[&str] = &[
    "docker-compose.yml",
    "docker-compose.yaml",
    "compose.yml",
    "compose.yaml",
];

pub(super) fn collect(root: &Path) -> Vec<PortEntry> {
    let mut entries = Vec::new();
    for name in FILES {
        let path = root.join(name);
        if !path.is_file() {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        parse(name, &text, &mut entries);
    }
    entries
}

fn parse(source: &str, text: &str, entries: &mut Vec<PortEntry>) {
    let mut in_services = false;
    let mut service = None;
    let mut ports_indent = None;
    for raw in text.lines() {
        let line = strip_comment(raw);
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        if let Some(base) = ports_indent {
            if indent > base {
                if let Some(port) = port_value(trimmed) {
                    entries.push(PortEntry {
                        source: source.to_string(),
                        kind: "compose",
                        service: service.clone(),
                        port,
                    });
                }
                continue;
            }
            ports_indent = None;
        }
        if indent == 0 {
            in_services = trimmed == "services:";
            service = None;
            continue;
        }
        if !in_services {
            continue;
        }
        if trimmed == "ports:" {
            ports_indent = Some(indent);
            continue;
        }
        if indent == 2 && trimmed.ends_with(':') && !trimmed.starts_with('-') {
            service = Some(
                trimmed
                    .trim_end_matches(':')
                    .trim_matches(|c| c == '"' || c == '\'')
                    .to_string(),
            );
        }
    }
}

fn port_value(trimmed: &str) -> Option<String> {
    let rest = trimmed
        .strip_prefix('-')
        .map(str::trim)
        .or_else(|| trimmed.strip_prefix("target:").map(str::trim))?;
    let rest = rest
        .strip_prefix("target:")
        .map(str::trim)
        .unwrap_or(rest);
    let value = rest
        .trim_matches(|c| c == '"' || c == '\'')
        .trim();
    if value.is_empty() || value.chars().any(char::is_whitespace) {
        return None;
    }
    Some(value.to_string())
}
