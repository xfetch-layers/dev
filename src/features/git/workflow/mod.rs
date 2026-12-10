use std::path::Path;

use serde_json::json;

use crate::features::FeatureResult;
use crate::features::util::resolve;

use super::context::Git;
use super::super::to_json;
use super::history::classify;

const HOOKS: &[&str] = &[
    "applypatch-msg",
    "pre-applypatch",
    "post-applypatch",
    "pre-commit",
    "pre-merge-commit",
    "prepare-commit-msg",
    "commit-msg",
    "post-commit",
    "pre-rebase",
    "post-checkout",
    "post-merge",
    "pre-push",
    "pre-receive",
    "update",
    "proc-receive",
    "post-receive",
    "post-update",
    "reference-transaction",
    "push-to-checkout",
    "pre-auto-gc",
    "post-rewrite",
    "sendemail-validate",
    "fsmonitor-watchman",
    "post-index-change",
];

pub(crate) fn commit(args: &[String]) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut free = false;
    let mut words = Vec::new();
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "--free" => free = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(commit_help())),
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{}", commit_help()));
            }
            value => words.push(value.to_string()),
        }
    }
    if words.is_empty() {
        return Err(format!("missing commit message\n\n{}", commit_help()));
    }
    let message = words.join(" ");
    let errors = validate_commit(&message, free);

    let value = json!({
        "valid": errors.is_empty(),
        "message": message.lines().next().unwrap_or(""),
        "errors": errors,
    });
    let output = if json_output {
        to_json(&value)?
    } else if errors.is_empty() {
        format!("valid: {}", message.lines().next().unwrap_or(""))
    } else {
        let mut text = "invalid commit message\n".to_string();
        for error in &errors {
            text.push_str(&format!("- {error}\n"));
        }
        text.truncate(text.trim_end().len());
        text
    };
    if errors.is_empty() {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::invalid(output))
    }
}

pub(crate) fn validate_commit(message: &str, free: bool) -> Vec<String> {
    let mut errors = Vec::new();
    let subject = message.lines().next().unwrap_or("").trim();
    if subject.is_empty() {
        errors.push("subject line is empty".to_string());
        return errors;
    }
    if subject.chars().count() > 72 {
        errors.push(format!(
            "subject is {} characters (maximum 72)",
            subject.chars().count()
        ));
    }
    if subject.ends_with('.') {
        errors.push("subject must not end with a period".to_string());
    }
    if free {
        return errors;
    }
    let Some((header, description)) = subject.split_once(": ") else {
        errors.push("expected 'type(scope): description'".to_string());
        return errors;
    };
    if description.trim().is_empty() {
        errors.push("description after ': ' is empty".to_string());
    }
    let header = header.trim_end_matches('!');
    let (kind, scope) = match header.split_once('(') {
        Some((kind, rest)) => match rest.strip_suffix(')') {
            Some(scope) => (kind, Some(scope)),
            None => {
                errors.push("scope must be closed with ')'".to_string());
                (header, None)
            }
        },
        None => (header, None),
    };
    if !is_known_type(kind) {
        errors.push(format!(
            "unknown commit type '{kind}' (expected one of feat, fix, docs, style, refactor, perf, test, build, ci, chore, revert)"
        ));
    }
    if let Some(scope) = scope {
        if scope.is_empty() {
            errors.push("scope must not be empty".to_string());
        } else if !scope
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_' | '.'))
        {
            errors.push("scope must be lowercase alphanumeric, '-', '_' or '.'".to_string());
        }
    }
    errors
}

fn is_known_type(kind: &str) -> bool {
    matches!(
        classify(&format!("{kind}: x")),
        "feat" | "fix" | "docs" | "style" | "refactor" | "perf" | "test" | "build" | "ci" | "chore"
            | "revert"
    )
}

pub(crate) fn hooks(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(hooks_help())),
            other => return Err(format!("unknown argument '{other}'\n\n{}", hooks_help())),
        }
    }

    let git = Git { cwd };
    git.root()?;
    let hooks_path = git
        .run(&["rev-parse", "--git-path", "hooks"])
        .unwrap_or_else(|_| ".git/hooks".to_string());
    let hooks_dir = resolve(cwd, &hooks_path);
    let custom = git.ok(&["config", "--get", "core.hooksPath"]);

    let mut entries = Vec::new();
    let mut installed = 0;
    for name in HOOKS {
        let path = hooks_dir.join(name);
        let exists = path.is_file();
        let executable = exists && is_executable(&path);
        let sample = hooks_dir.join(format!("{name}.sample")).is_file();
        if exists {
            installed += 1;
        }
        entries.push(json!({
            "name": name,
            "installed": exists,
            "executable": executable,
            "sample": sample,
        }));
    }

    let value = json!({
        "hooks_dir": hooks_dir.display().to_string(),
        "custom_hooks_path": custom,
        "installed": installed,
        "available": HOOKS.len(),
        "hooks": entries,
    });
    let output = if json_output {
        to_json(&value)?
    } else {
        let mut text = format!(
            "hooks dir: {}\ninstalled: {installed}/{}\n",
            hooks_dir.display(),
            HOOKS.len()
        );
        if let Some(custom) = value["custom_hooks_path"].as_str() {
            text.push_str(&format!("core.hooksPath: {custom}\n"));
        }
        text.push('\n');
        for entry in &entries {
            let name = entry["name"].as_str().unwrap_or("");
            let status = if entry["installed"].as_bool().unwrap_or(false) {
                if entry["executable"].as_bool().unwrap_or(false) {
                    "installed"
                } else {
                    "not executable"
                }
            } else if entry["sample"].as_bool().unwrap_or(false) {
                "sample only"
            } else {
                "missing"
            };
            text.push_str(&format!("{name:<24} {status}\n"));
        }
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}

fn is_executable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(path)
            .map(|metadata| metadata.permissions().mode() & 0o111 != 0)
            .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        true
    }
}

pub(crate) fn commit_help() -> String {
    "Usage: xfetch dev git commit <message> [--free] [--json]\n\nValidate a commit message (Conventional Commits by default).\n\nOptions:\n  --free    Only check structure (length, trailing period)\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

fn hooks_help() -> String {
    "Usage: xfetch dev git hooks [--json]\n\nList git hooks, their installation state and permissions.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_conventional_commit() {
        assert!(validate_commit("feat(cli): add branch summary", false).is_empty());
    }

    #[test]
    fn rejects_unknown_type() {
        let errors = validate_commit("update: something", false);
        assert!(errors.iter().any(|error| error.contains("unknown commit type")));
    }

    #[test]
    fn rejects_long_subject_and_period() {
        let long = format!("feat: {}", "x".repeat(80));
        assert!(validate_commit(&long, true).iter().any(|error| error.contains("maximum 72")));
        assert!(validate_commit("fix: done.", true).iter().any(|error| error.contains("period")));
    }
}
