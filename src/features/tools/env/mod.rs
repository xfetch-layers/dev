use serde_json::json;

use crate::features::FeatureResult;
use crate::features::util;

pub(crate) fn env(args: &[String]) -> Result<FeatureResult, String> {
    let (json_output, help) = parse_json(args, env_help)?;
    if help {
        return Ok(FeatureResult::ok(env_help()));
    }
    let ci = [
        ("GITHUB_ACTIONS", "github"),
        ("GITLAB_CI", "gitlab"),
        ("CIRCLECI", "circleci"),
        ("TRAVIS", "travis"),
        ("JENKINS_URL", "jenkins"),
        ("BUILDKITE", "buildkite"),
        ("TF_BUILD", "azure"),
        ("DRONE", "drone"),
    ]
    .iter()
    .find(|(variable, _)| std::env::var_os(variable).is_some())
    .map(|(_, provider)| (*provider).to_string())
    .or_else(|| {
        std::env::var_os("CI")
            .filter(|value| value == "true" || value == "1")
            .map(|_| "unknown".to_string())
    })
    .unwrap_or_else(|| "local".to_string());

    let path_entries = std::env::var_os("PATH")
        .map(|path| std::env::split_paths(&path).count())
        .unwrap_or(0);
    let secret_vars: Vec<String> = std::env::vars()
        .filter(|(name, value)| {
            !value.is_empty()
                && ["KEY", "TOKEN", "SECRET", "PASS", "CREDENTIAL", "AUTH"]
                    .iter()
                    .any(|needle| name.to_ascii_uppercase().contains(needle))
        })
        .map(|(name, _)| name)
        .collect();

    let value = json!({
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "family": std::env::consts::FAMILY,
        "shell": std::env::var("SHELL").ok(),
        "terminal": std::env::var("TERM").ok(),
        "lang": std::env::var("LANG").ok(),
        "lc_all": std::env::var("LC_ALL").ok(),
        "timezone": std::env::var("TZ").ok(),
        "ci": ci,
        "path_entries": path_entries,
        "secret_env_vars": secret_vars.len(),
    });
    let output = if json_output {
        crate::features::to_json(&value)?
    } else {
        let mut text = String::new();
        text.push_str(&format!(
            "os: {} ({}, {})\n",
            value["os"].as_str().unwrap_or(""),
            value["arch"].as_str().unwrap_or(""),
            value["family"].as_str().unwrap_or("")
        ));
        for key in ["shell", "terminal", "lang", "lc_all", "timezone"] {
            text.push_str(&format!(
                "{key}: {}\n",
                value[key].as_str().unwrap_or("unset")
            ));
        }
        text.push_str(&format!("ci: {ci}\n"));
        text.push_str(&format!("path entries: {path_entries}\n"));
        text.push_str(&format!("secret-like env vars set: {}", secret_vars.len()));
        text
    };
    Ok(FeatureResult::ok(output))
}

pub(crate) fn toolchain(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let (json_output, help) = parse_json(args, toolchain_help)?;
    if help {
        return Ok(FeatureResult::ok(toolchain_help()));
    }
    let root = util::project_root(cwd)?;
    let pins = util::pinned_toolchain(&root);
    let mut entries = Vec::new();
    let mut mismatches = 0;
    for pin in &pins {
        let installed = util::tool_version(&pin.tool);
        let matches = installed
            .as_deref()
            .map(|value| util::version_matches(value, &pin.expected))
            .unwrap_or(false);
        if !matches {
            mismatches += 1;
        }
        entries.push(json!({
            "tool": pin.tool,
            "expected": pin.expected,
            "source": pin.source,
            "installed": installed,
            "matches": matches,
        }));
    }
    let value = json!({ "pins": entries.len(), "mismatches": mismatches, "toolchain": entries });
    let output = if json_output {
        crate::features::to_json(&value)?
    } else if entries.is_empty() {
        "no pinned toolchain files found".to_string()
    } else {
        let mut text = format!("pinned tools: {}  mismatches: {mismatches}\n\n", entries.len());
        for entry in &entries {
            text.push_str(&format!(
                "{:<8} expected {:<14} installed {:<22} {:<10} ({})\n",
                entry["tool"].as_str().unwrap_or(""),
                entry["expected"].as_str().unwrap_or(""),
                entry["installed"].as_str().unwrap_or("not found"),
                if entry["matches"].as_bool().unwrap_or(false) { "ok" } else { "mismatch" },
                entry["source"].as_str().unwrap_or("")
            ));
        }
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}

fn parse_json(args: &[String], help: fn() -> String) -> Result<(bool, bool), String> {
    let mut json_output = false;
    let mut help_requested = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => help_requested = true,
            other => return Err(format!("unknown argument '{other}'\n\n{}", help())),
        }
    }
    Ok((json_output, help_requested))
}

fn env_help() -> String {
    "Usage: xfetch dev tools env [--json]\n\nSnapshot OS, shell, terminal, CI, locale and PATH facts (secrets are not printed).\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

fn toolchain_help() -> String {
    "Usage: xfetch dev tools toolchain [--json]\n\nCompare pinned toolchain versions with installed tools.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
