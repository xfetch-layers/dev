mod help;
use help::help;
use super::dockerfiles::{discover_dockerfiles, parse_dockerfile};

use serde_json::{Value, json};

use crate::features::FeatureResult;
use crate::features::util::project_root;
use crate::features::to_json;

use super::paths::relative;

pub(crate) fn container(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(json_output) = crate::features::util::parse_json_args(args, help)? else {
        return Ok(FeatureResult::ok(help()));
    };
    let root = project_root(cwd)?;
    let dockerfiles = discover_dockerfiles(&root);
    let mut parsed = Vec::new();
    for path in &dockerfiles {
        let (stages, base_images, expose, user, has_cmd) = parse_dockerfile(path);
        parsed.push(json!({
            "path": relative(&root, path),
            "stages": stages,
            "base_images": base_images,
            "expose": expose,
            "user": user,
            "has_cmd": has_cmd,
        }));
    }
    let compose: Vec<String> = ["docker-compose.yml", "docker-compose.yaml", "compose.yml", "compose.yaml"]
        .iter()
        .filter(|name| root.join(name).is_file())
        .map(|name| (*name).to_string())
        .collect();
    let devcontainer = root.join(".devcontainer/devcontainer.json").is_file()
        || root.join("devcontainer.json").is_file();
    let dockerignore = root.join(".dockerignore").is_file();

    let value = json!({
        "dockerfiles": parsed,
        "compose": compose,
        "devcontainer": devcontainer,
        "dockerignore": dockerignore,
    });
    let output = if json_output {
        to_json(&value)?
    } else if parsed.is_empty() && compose.is_empty() {
        "no container configuration found".to_string()
    } else {
        let mut text = String::new();
        for entry in &parsed {
            text.push_str(&format!(
                "Dockerfile {}: {} stage(s), base {} , cmd {}\n",
                entry["path"].as_str().unwrap_or(""),
                entry["stages"].as_u64().unwrap_or(0),
                entry["base_images"].as_array().map(|images| images.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")).unwrap_or_default(),
                if entry["has_cmd"].as_bool().unwrap_or(false) { "yes" } else { "no" }
            ));
        }
        if !compose.is_empty() {
            text.push_str(&format!("compose: {}\n", compose.join(", ")));
        }
        text.push_str(&format!(
            ".dockerignore: {}\ndevcontainer: {}\n",
            if dockerignore { "yes" } else { "no" },
            if devcontainer { "yes" } else { "no" }
        ));
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}

#[cfg(test)]
mod tests;
