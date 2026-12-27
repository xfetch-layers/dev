use serde_json::{Map, Value, json};

use crate::features::to_json;
use crate::features::util;

pub(super) fn output(
    cwd: Option<&str>,
    json_output: bool,
    line_output: bool,
) -> Result<String, String> {
    let root = util::project_root(cwd)?;
    let project = crate::features::project::detect_project(&root);
    let mut tools = Map::new();
    for (name, version) in crate::features::tools::collect_versions() {
        if matches!(
            name.as_str(),
            "rustc" | "cargo" | "node" | "python3" | "go" | "docker"
        ) {
            tools.insert(
                name,
                version
                    .map(Value::String)
                    .unwrap_or(Value::Null),
            );
        }
    }

    let counts = line_output.then(|| crate::features::review::lines::summary(cwd));
    let mut value = json!({
        "project": project.json(),
        "tools": Value::Object(tools),
    });
    if let Some(counts) = &counts {
        value["lines"] = json!({
            "code": counts.code,
            "comments": counts.comments,
            "blank": counts.blank,
        });
    }
    let output = if json_output {
        to_json(&value)?
    } else {
        let mut text = project.text();
        text.push_str("\n\ntools:");
        for (name, version) in value["tools"].as_object().into_iter().flatten() {
            text.push_str(&format!(
                "\n  {name}: {}",
                version.as_str().unwrap_or("not found")
            ));
        }
        if let Some(counts) = &counts {
            text.push_str(&format!(
                "\n\nlines: code {}, comments {}, blank {}",
                counts.code, counts.comments, counts.blank
            ));
        }
        text
    };
    Ok(output)
}
