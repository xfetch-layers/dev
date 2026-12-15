use crate::features::util;

use super::clean_version;

pub(super) fn deps(text: &str) -> Vec<(String, Option<String>)> {
    let Some(value) = util::parse_toml(text) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    if let Some(deps) = value
        .get("project")
        .and_then(|project| project.get("dependencies"))
        .and_then(toml::Value::as_array)
    {
        push_requirements(deps, &mut out);
    }
    if let Some(groups) = value
        .get("project")
        .and_then(|project| project.get("optional-dependencies"))
        .and_then(toml::Value::as_table)
    {
        for list in groups.values() {
            if let Some(deps) = list.as_array() {
                push_requirements(deps, &mut out);
            }
        }
    }
    if let Some(table) = value
        .get("tool")
        .and_then(|tool| tool.get("poetry"))
        .and_then(|poetry| poetry.get("dependencies"))
        .and_then(toml::Value::as_table)
    {
        for (name, value) in table {
            if name.eq_ignore_ascii_case("python") {
                continue;
            }
            let version = match value {
                toml::Value::String(version) => clean_version(version),
                toml::Value::Table(inner) => inner
                    .get("version")
                    .and_then(toml::Value::as_str)
                    .and_then(clean_version),
                _ => None,
            };
            out.push((canonical_python(name), version));
        }
    }
    if let Some(groups) = value
        .get("dependency-groups")
        .and_then(toml::Value::as_table)
    {
        for list in groups.values() {
            if let Some(deps) = list.as_array() {
                push_requirements(deps, &mut out);
            }
        }
    }
    out
}

pub(super) fn requirements(text: &str) -> Vec<(String, Option<String>)> {
    text.lines().filter_map(parse_requirement).collect()
}

fn push_requirements(values: &[toml::Value], out: &mut Vec<(String, Option<String>)>) {
    for value in values.iter().filter_map(toml::Value::as_str) {
        if let Some(parsed) = parse_requirement(value) {
            out.push(parsed);
        }
    }
}

fn parse_requirement(text: &str) -> Option<(String, Option<String>)> {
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

fn canonical_python(name: &str) -> String {
    name.trim().to_ascii_lowercase().replace('_', "-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_requirement_formats() {
        assert_eq!(
            parse_requirement("fastapi[all]>=0.115"),
            Some(("fastapi".to_string(), Some("0.115".to_string())))
        );
        assert_eq!(
            parse_requirement("Django==5.0"),
            Some(("django".to_string(), Some("5.0".to_string())))
        );
        assert_eq!(parse_requirement("# comment"), None);
        assert_eq!(parse_requirement("-r other.txt"), None);
    }
}
