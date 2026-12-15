use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::features::FeatureResult;
use crate::features::project::root as project_root;
use crate::features::to_json;

use super::args::parse_json;
use super::paths::relative;

pub(crate) fn container(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let (json_output, help) = parse_json(args, container_help)?;
    if help {
        return Ok(FeatureResult::ok(container_help()));
    }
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

fn discover_dockerfiles(root: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .map(|name| name.starts_with("Dockerfile") || name.ends_with(".Dockerfile"))
                    .unwrap_or(false)
        })
        .collect();
    files.sort();
    files
}

fn parse_dockerfile(path: &Path) -> (u64, Vec<String>, Vec<String>, Option<String>, bool) {
    let Ok(text) = std::fs::read_to_string(path) else {
        return (0, Vec::new(), Vec::new(), None, false);
    };
    let mut stages = 0u64;
    let mut base_images = Vec::new();
    let mut expose = Vec::new();
    let mut user = None;
    let mut has_cmd = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        match parts.next().map(str::to_ascii_uppercase).as_deref() {
            Some("FROM") => {
                stages += 1;
                if let Some(image) = parts.next() {
                    base_images.push(image.to_string());
                }
            }
            Some("EXPOSE") => expose.extend(parts.map(str::to_string)),
            Some("USER") => user = parts.next().map(str::to_string),
            Some("CMD") | Some("ENTRYPOINT") => has_cmd = true,
            _ => {}
        }
    }
    (stages, base_images, expose, user, has_cmd)
}

fn container_help() -> String {
    "Usage: xfetch dev project container [--json]\n\nDetect Dockerfiles, Compose and devcontainer configuration.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_dockerfile_stages() {
        let dir = std::env::temp_dir().join(format!("xfetch-dev-eco-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("Dockerfile");
        std::fs::write(&path, "FROM rust:1 AS build\nFROM debian\nEXPOSE 8080\nCMD [\"x\"]\n").unwrap();
        let (stages, images, expose, user, has_cmd) = parse_dockerfile(&path);
        assert_eq!(stages, 2);
        assert_eq!(images, vec!["rust:1", "debian"]);
        assert_eq!(expose, vec!["8080"]);
        assert!(user.is_none());
        assert!(has_cmd);
        let _ = std::fs::remove_dir_all(dir);
    }
}
