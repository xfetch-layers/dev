use super::super::clean_version;

pub(super) fn push_requirements(values: &[toml::Value], out: &mut Vec<(String, Option<String>)>) {
    for value in values.iter().filter_map(toml::Value::as_str) {
        if let Some(parsed) = parse_requirement(value) {
            out.push(parsed);
        }
    }
}

pub(super) fn parse_requirement(text: &str) -> Option<(String, Option<String>)> {
    let line = text.trim();
    if line.is_empty() || line.starts_with('#') {
        return None;
    }
    let line = line.split('#').next().unwrap_or(line).trim();
    if line.is_empty() || line.starts_with('-') {
        return None;
    }
    let end = line
        .find(|value: char| {
            value.is_whitespace()
                || matches!(value, '<' | '>' | '=' | '!' | '~' | '[' | ';' | '@')
        })
        .unwrap_or(line.len());
    let name = canonical_python(&line[..end]);
    if name.is_empty() {
        return None;
    }
    Some((name, clean_version(&line[end..])))
}

pub(super) fn canonical_python(name: &str) -> String {
    name.trim().to_ascii_lowercase().replace('_', "-")
}
