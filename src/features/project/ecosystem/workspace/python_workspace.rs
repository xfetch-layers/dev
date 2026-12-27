use toml::Value;

pub(super) fn patterns(value: &Value) -> Vec<String> {
    let mut patterns: Vec<String> = value
        .get("tool")
        .and_then(|tool| tool.get("uv"))
        .and_then(|uv| uv.get("workspace"))
        .and_then(|workspace| workspace.get("members"))
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    if let Some(packages) = value
        .get("tool")
        .and_then(|tool| tool.get("poetry"))
        .and_then(|poetry| poetry.get("packages"))
        .and_then(Value::as_array)
    {
        for package in packages {
            let (base, include) = match package {
                Value::String(include) => ("", include.as_str()),
                Value::Table(table) => (
                    table.get("from").and_then(Value::as_str).unwrap_or(""),
                    table.get("include").and_then(Value::as_str).unwrap_or(""),
                ),
                _ => continue,
            };
            if include.is_empty() {
                continue;
            }
            patterns.push(if base.is_empty() {
                include.to_string()
            } else {
                format!("{base}/{include}")
            });
        }
    }
    patterns
}
