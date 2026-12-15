use serde_json::json;

use crate::features::FeatureResult;
use crate::features::project::{detect, root as project_root};
use crate::features::to_json;

use super::args::parse_json;

pub(crate) fn gitignore(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let (json_output, help) = parse_json(args, gitignore_help)?;
    if help {
        return Ok(FeatureResult::ok(gitignore_help()));
    }
    let root = project_root(cwd)?;
    let project = detect::detect(&root);
    let path = root.join(".gitignore");
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let patterns: Vec<String> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_string)
        .collect();

    let mut expected: Vec<(String, &str)> = vec![
        (".DS_Store".to_string(), "macOS"),
        ("*.log".to_string(), "generic"),
    ];
    for language in &project.languages {
        match language.as_str() {
            "Rust" => expected.push(("/target".to_string(), "Rust")),
            "JavaScript/TypeScript" | "TypeScript" => {
                expected.push(("node_modules".to_string(), "Node"));
                expected.push((".env".to_string(), "Node"));
            }
            "Python" => {
                expected.push(("__pycache__".to_string(), "Python"));
                expected.push((".venv".to_string(), "Python"));
                expected.push(("*.pyc".to_string(), "Python"));
            }
            "Java" | "Java/Kotlin" | "Kotlin" => {
                expected.push(("build/".to_string(), "JVM"));
                expected.push((".gradle/".to_string(), "JVM"));
            }
            "Go" => expected.push(("*.test".to_string(), "Go")),
            _ => {}
        }
    }
    let missing: Vec<String> = expected
        .iter()
        .filter(|(pattern, _)| !patterns.iter().any(|entry| entry == pattern))
        .map(|(pattern, _)| pattern.clone())
        .collect();

    let value = json!({
        "present": path.is_file(),
        "patterns": patterns.len(),
        "suggested": expected.iter().map(|(pattern, ecosystem)| json!({ "pattern": pattern, "ecosystem": ecosystem, "present": !missing.contains(pattern) })).collect::<Vec<_>>(),
        "missing": missing,
    });
    let output = if json_output {
        to_json(&value)?
    } else {
        let mut text = format!(
            ".gitignore: {}\npatterns: {}\n",
            if path.is_file() { "present" } else { "missing" },
            patterns.len()
        );
        if missing.is_empty() {
            text.push_str("all suggested patterns are present");
        } else {
            text.push_str("suggested additions:\n");
            for pattern in &missing {
                text.push_str(&format!("  {pattern}\n"));
            }
            text.truncate(text.trim_end().len());
        }
        text
    };
    Ok(FeatureResult::ok(output))
}

fn gitignore_help() -> String {
    "Usage: xfetch dev project gitignore [--json]\n\nSuggest .gitignore patterns for the detected project type.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
