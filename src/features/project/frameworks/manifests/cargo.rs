use crate::features::util;

use super::clean_version;

pub(super) fn deps(text: &str) -> Vec<(String, Option<String>)> {
    let Some(value) = util::parse_toml(text) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
        if let Some(table) = value.get(section).and_then(toml::Value::as_table) {
            collect_table(table, &mut out);
        }
    }
    if let Some(table) = value
        .get("workspace")
        .and_then(|workspace| workspace.get("dependencies"))
        .and_then(toml::Value::as_table)
    {
        collect_table(table, &mut out);
    }
    if let Some(targets) = value.get("target").and_then(toml::Value::as_table) {
        for target in targets.values() {
            for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
                if let Some(table) = target.get(section).and_then(toml::Value::as_table) {
                    collect_table(table, &mut out);
                }
            }
        }
    }
    out
}

fn collect_table(table: &toml::Table, out: &mut Vec<(String, Option<String>)>) {
    for (name, value) in table {
        let version = match value {
            toml::Value::String(version) => clean_version(version),
            toml::Value::Table(inner) => inner
                .get("version")
                .and_then(toml::Value::as_str)
                .and_then(clean_version),
            _ => None,
        };
        out.push((name.to_ascii_lowercase(), version));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cargo() {
        let cargo = r#"
            [dependencies]
            axum = "0.8"
            tauri = { version = "2.0", features = ["devtools"] }
        "#;
        let deps = deps(cargo);
        assert!(deps.contains(&("axum".to_string(), Some("0.8".to_string()))));
        assert!(deps.contains(&("tauri".to_string(), Some("2.0".to_string()))));
    }
}
