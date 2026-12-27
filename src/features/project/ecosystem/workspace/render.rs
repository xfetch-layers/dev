use serde_json::Value;

pub(super) fn text(ecosystems: &[&str], members: &[Value], duplicates: &[Value]) -> String {
    let mut text = format!("ecosystems: {}\n", ecosystems.join(", "));
    text.push_str(&format!("workspace members: {}\n", members.len()));
    for member in members {
        let label = format!(
            "{} {}",
            member["name"].as_str().unwrap_or(""),
            member["version"].as_str().unwrap_or("")
        );
        text.push_str(&format!(
            "  {} ({label}, {})\n",
            member["path"].as_str().unwrap_or(""),
            member["ecosystem"].as_str().unwrap_or("")
        ));
    }
    if duplicates.is_empty() {
        text.push_str("no duplicate dependency versions");
    } else {
        text.push_str("duplicate dependency versions:\n");
        for entry in duplicates {
            text.push_str(&format!(
                "  {} {}: {}\n",
                entry["ecosystem"].as_str().unwrap_or(""),
                entry["name"].as_str().unwrap_or(""),
                entry["versions"]
                    .as_array()
                    .map(|versions| {
                        versions
                            .iter()
                            .filter_map(Value::as_str)
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .unwrap_or_default()
            ));
        }
        text.truncate(text.trim_end().len());
    }
    text
}
