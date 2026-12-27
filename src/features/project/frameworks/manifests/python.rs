use crate::features::util;

use super::clean_version;

mod parse;
use parse::{canonical_python, parse_requirement, push_requirements};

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

#[cfg(test)]
mod tests;
