use serde_json::json;

use crate::features::FeatureResult;
use crate::features::project::{detect, root as project_root};
use crate::features::to_json;

use super::args::parse_json_flag;
use super::files::{find_license, find_readme};

pub(crate) fn structure(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(json_output) = parse_json_flag(args, structure_help)? else {
        return Ok(FeatureResult::ok(structure_help()));
    };
    let root = project_root(cwd)?;
    let project = detect::detect(&root);
    let mut expected: Vec<(String, bool)> = vec![
        ("README".to_string(), find_readme(&root).is_some()),
        ("LICENSE".to_string(), find_license(&root).is_some()),
        (".gitignore".to_string(), root.join(".gitignore").is_file()),
    ];
    for language in &project.languages {
        match language.as_str() {
            "Rust" => {
                expected.push(("Cargo.toml".to_string(), root.join("Cargo.toml").is_file()));
                expected.push((
                    "src/{main,lib}.rs".to_string(),
                    root.join("src/main.rs").is_file() || root.join("src/lib.rs").is_file(),
                ));
            }
            "JavaScript/TypeScript" | "TypeScript" => {
                expected.push(("package.json".to_string(), root.join("package.json").is_file()));
                expected.push((
                    "src/ or index.{js,ts}".to_string(),
                    root.join("src").is_dir() || root.join("index.js").is_file() || root.join("index.ts").is_file(),
                ));
            }
            "Python" => expected.push((
                "pyproject.toml / requirements.txt".to_string(),
                root.join("pyproject.toml").is_file() || root.join("requirements.txt").is_file() || root.join("setup.py").is_file(),
            )),
            "Go" => {
                expected.push(("go.mod".to_string(), root.join("go.mod").is_file()));
                expected.push((
                    "main.go or cmd/".to_string(),
                    root.join("main.go").is_file() || root.join("cmd").is_dir(),
                ));
            }
            _ => {}
        }
    }
    let missing: Vec<String> = expected
        .iter()
        .filter(|(_, present)| !present)
        .map(|(name, _)| name.clone())
        .collect();
    let value = json!({
        "languages": project.languages,
        "checks": expected.iter().map(|(name, present)| json!({ "path": name, "present": present })).collect::<Vec<_>>(),
        "missing": missing,
        "complete": missing.is_empty(),
    });
    let output = if json_output {
        to_json(&value)?
    } else {
        let mut text = String::new();
        for (name, present) in &expected {
            text.push_str(&format!("[{}] {name}\n", if *present { "ok" } else { "missing" }));
        }
        text.truncate(text.trim_end().len());
        text
    };
    if missing.is_empty() {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::invalid(output))
    }
}

fn structure_help() -> String {
    "Usage: xfetch dev project structure [--json]\n\nCheck expected files for the detected project type.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
