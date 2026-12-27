mod help;
use help::help;
mod count;
use count::{json_package_count, line_count, non_comment_lines, non_empty_lines, toml_package_count};

use serde_json::json;

use crate::features::FeatureResult;
use crate::features::util::project_root;
use crate::features::to_json;

pub(crate) fn deps(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(json_output) = crate::features::util::parse_json_args(args, help)? else {
        return Ok(FeatureResult::ok(help()));
    };
    let root = project_root(cwd)?;
    let mut managers = Vec::new();
    let mut add = |name: &str, file: &str, entries: Option<u64>| {
        if root.join(file).is_file() {
            managers.push(json!({ "manager": name, "file": file, "entries": entries }));
        }
    };
    add("cargo", "Cargo.lock", toml_package_count(&root.join("Cargo.lock")));
    add("npm", "package-lock.json", json_package_count(&root.join("package-lock.json")));
    add("pnpm", "pnpm-lock.yaml", Some(line_count(&root.join("pnpm-lock.yaml"), |line| line.starts_with("  /") || line.starts_with("  '"))));
    add("yarn", "yarn.lock", Some(line_count(&root.join("yarn.lock"), |line| !line.starts_with(' ') && line.trim_end().ends_with(':'))));
    add("poetry", "poetry.lock", Some(line_count(&root.join("poetry.lock"), |line| line == "[[package]]")));
    add("uv", "uv.lock", Some(line_count(&root.join("uv.lock"), |line| line == "[[package]]")));
    add("pip", "requirements.txt", Some(non_comment_lines(&root.join("requirements.txt"))));
    add("go", "go.sum", Some(non_empty_lines(&root.join("go.sum"))));
    add("bundler", "Gemfile.lock", None);
    add("composer", "composer.lock", json_package_count(&root.join("composer.lock")));
    let mixed = managers.len() > 1;

    let value = json!({ "managers": managers, "mixed": mixed });
    let output = if json_output {
        to_json(&value)?
    } else if managers.is_empty() {
        "no lockfiles found".to_string()
    } else {
        let mut text = String::new();
        for manager in &managers {
            text.push_str(&format!(
                "{:<8} {:<20} {}\n",
                manager["manager"].as_str().unwrap_or(""),
                manager["file"].as_str().unwrap_or(""),
                manager["entries"]
                    .as_u64()
                    .map(|entries| entries.to_string())
                    .unwrap_or_else(|| "?".to_string())
            ));
        }
        if mixed {
            text.push_str("\nwarning: multiple ecosystems with lockfiles");
        }
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}
