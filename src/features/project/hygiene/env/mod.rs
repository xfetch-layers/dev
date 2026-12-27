mod help;
use help::help;
mod render;

use reviewers::formats::env::keys;

use crate::features::util::{parse_json_args, project_root, read_text};
use crate::features::{FeatureResult, to_json};

const ENV_FILES: &[&str] = &[".env", ".env.example", ".env.sample"];
const TEMPLATE_ORDER: &[&str] = &[".env.example", ".env.sample", ".env"];
const MAX_ENV_BYTES: u64 = 256 * 1024;

struct EnvFile {
    name: &'static str,
    keys: Vec<String>,
}

pub(crate) fn env(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(json_output) = parse_json_args(args, help)? else {
        return Ok(FeatureResult::ok(help()));
    };
    let root = project_root(cwd)?;
    let mut files = Vec::new();
    for name in ENV_FILES {
        let path = root.join(name);
        if !path.is_file() {
            continue;
        }
        let text = read_text(&path, MAX_ENV_BYTES)?;
        files.push(EnvFile {
            name,
            keys: keys(&text),
        });
    }

    let Some(template) = TEMPLATE_ORDER
        .iter()
        .copied()
        .find(|name| files.iter().any(|file| file.name == *name))
    else {
        let output = if json_output {
            to_json(&render::no_env_value())?
        } else {
            "no .env, .env.example or .env.sample".to_string()
        };
        return Ok(FeatureResult::ok(output));
    };
    let template_keys = files
        .iter()
        .find(|file| file.name == template)
        .map(|file| file.keys.as_slice())
        .unwrap_or(&[]);
    let mut missing = Vec::new();
    let mut extra = Vec::new();
    for file in &files {
        if file.name == template {
            continue;
        }
        for key in template_keys {
            if !file.keys.contains(key) {
                missing.push((file.name, key.as_str()));
            }
        }
        for key in &file.keys {
            if !template_keys.contains(key) {
                extra.push((file.name, key.as_str()));
            }
        }
    }
    let in_sync = missing.is_empty() && extra.is_empty();
    let output = if json_output {
        to_json(&render::value(
            template, &files, &missing, &extra, in_sync,
        ))?
    } else {
        render::text(template, &files, &missing, &extra, in_sync)
    };
    Ok(FeatureResult::ok(output))
}

#[cfg(test)]
mod tests;
