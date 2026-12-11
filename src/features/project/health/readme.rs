use serde_json::{Value, json};

use crate::features::FeatureResult;
use crate::features::project::root as project_root;
use crate::features::to_json;
use crate::features::util;

use super::args::parse_json_flag;
use super::files::find_readme;

pub(crate) fn readme(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(json_output) = parse_json_flag(args, readme_help)? else {
        return Ok(FeatureResult::ok(readme_help()));
    };
    let root = project_root(cwd)?;
    let Some(path) = find_readme(&root) else {
        let value = json!({
            "path": Value::Null,
            "valid": false,
            "checks": { "title": false, "install": false, "usage": false, "license": false, "contributing": false, "tests": false, "badges": false },
            "errors": ["no README file found"],
        });
        let output = if json_output {
            to_json(&value)?
        } else {
            "invalid: no README file found".to_string()
        };
        return Ok(FeatureResult::invalid(output));
    };
    let text = util::read_text(&path, 256 * 1024)?;
    let lower = text.to_ascii_lowercase();
    let trimmed = text.trim_start();
    let title = trimmed.starts_with("# ") || trimmed.starts_with('#');
    let install = lower.contains("install");
    let usage = lower.contains("usage") || lower.contains("getting started") || lower.contains("quick start");
    let license = lower.contains("license");
    let contributing = lower.contains("contribut");
    let tests = lower.contains("test");
    let badges = text.contains("[![") || text.contains("![");
    let required = [title, install, usage, license];
    let valid = required.iter().all(|value| *value);
    let value = json!({
        "path": util::display_path(&path),
        "valid": valid,
        "checks": {
            "title": title,
            "install": install,
            "usage": usage,
            "license": license,
            "contributing": contributing,
            "tests": tests,
            "badges": badges,
        },
    });
    let output = if json_output {
        to_json(&value)?
    } else {
        let mut text = format!("README: {}\n", util::display_path(&path));
        for (name, ok) in [
            ("title", title),
            ("install", install),
            ("usage", usage),
            ("license", license),
            ("contributing", contributing),
            ("tests", tests),
            ("badges", badges),
        ] {
            text.push_str(&format!("[{}] {name}\n", if ok { "ok" } else { "warn" }));
        }
        text.truncate(text.trim_end().len());
        text
    };
    if valid {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::invalid(output))
    }
}

fn readme_help() -> String {
    "Usage: xfetch dev project readme [--json]\n\nCheck README structure (title, install, usage, license, contributing, tests, badges).\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
