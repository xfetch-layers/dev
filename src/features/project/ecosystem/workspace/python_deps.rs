use toml::Value;

use super::model::Part;

pub(super) fn collect(manifest: &Value, part: &mut Part) {
    if let Some(items) = manifest
        .get("project")
        .and_then(|project| project.get("dependencies"))
        .and_then(Value::as_array)
    {
        for item in items.iter().filter_map(Value::as_str) {
            if let Some((name, version)) = requirement(item) {
                part.dependency(&name, &version);
            }
        }
    }
    let Some(poetry) = manifest
        .get("tool")
        .and_then(|tool| tool.get("poetry"))
        .and_then(|poetry| poetry.get("dependencies"))
        .and_then(Value::as_table)
    else {
        return;
    };
    for (name, value) in poetry {
        if name.eq_ignore_ascii_case("python") {
            continue;
        }
        let version = value
            .as_str()
            .or_else(|| value.get("version").and_then(Value::as_str));
        if let Some(version) = version {
            part.dependency(name, version);
        }
    }
}

fn requirement(value: &str) -> Option<(String, String)> {
    let spec = value.split(';').next()?.trim();
    if spec.is_empty() || spec.starts_with('-') {
        return None;
    }
    let end = spec
        .find(|c: char| ['<', '>', '=', '!', '~', ' ', '['].contains(&c))
        .unwrap_or(spec.len());
    let name = spec[..end].trim();
    if name.is_empty() {
        return None;
    }
    let mut rest = spec[end..].trim();
    if let Some(extra) = rest.strip_prefix('[')
        && let Some(close) = extra.find(']')
    {
        rest = extra[close + 1..].trim();
    }
    if rest.is_empty() {
        return None;
    }
    Some((name.to_string(), rest.to_string()))
}
