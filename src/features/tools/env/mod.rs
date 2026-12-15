use serde_json::json;

use crate::features::FeatureResult;

use super::args::parse_json;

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

fn env_help() -> String {
    "Usage: xfetch dev tools env [--json]\n\nSnapshot OS, shell, terminal, CI, locale and PATH facts (secrets are not printed).\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
