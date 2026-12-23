mod help;
use help::help;

use serde_json::json;

use crate::features::{FeatureResult, to_json, util};

use super::versions::TOOLS;

pub(super) fn paths(args: &[String]) -> Result<FeatureResult, String> {
    if args.iter().any(|arg| util::is_help(arg)) {
        return Ok(FeatureResult::ok(help()));
    }
    let mut json_output = false;
    let mut names = Vec::new();
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(help())),
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{}", help()));
            }
            value => names.push(value.to_string()),
        }
    }
    if names.is_empty() {
        names.extend(TOOLS.iter().map(|(name, _)| (*name).to_string()));
    }
    let directories = util::path_directories();

    let mut entries = Vec::new();
    let mut duplicates = 0;
    for name in names {
        let found = util::find_in_paths(&name, &directories);
        if found.len() > 1 {
            duplicates += 1;
        }
        entries.push(json!({
            "name": name,
            "paths": found.iter().map(|path| path.display().to_string()).collect::<Vec<_>>(),
            "duplicate": found.len() > 1,
        }));
    }

    let value = json!({ "tools": entries, "duplicates": duplicates });
    let output = if json_output {
        to_json(&value)?
    } else {
        let mut text = String::new();
        for entry in &entries {
            let name = entry["name"].as_str().unwrap_or("");
            let paths = entry["paths"].as_array().map(Vec::as_slice).unwrap_or(&[]);
            if paths.is_empty() {
                text.push_str(&format!("{name}: not found\n"));
            } else if paths.len() == 1 {
                text.push_str(&format!(
                    "{name}: {}\n",
                    paths[0].as_str().unwrap_or("")
                ));
            } else {
                text.push_str(&format!("{name}: {} matches\n", paths.len()));
                for path in paths {
                    text.push_str(&format!("  {}\n", path.as_str().unwrap_or("")));
                }
            }
        }
        text.push_str(&format!("duplicates: {duplicates}"));
        text
    };
    Ok(FeatureResult::ok(output))
}

#[cfg(test)]
mod tests;
