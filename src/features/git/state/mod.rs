use std::collections::HashSet;

use serde_json::{Value, json};

use crate::features::FeatureResult;
use crate::features::util::{is_semver, unix_now};

use super::context::{Git, default_branch, parse_counts};
use super::super::to_json;

const STALE_AFTER_SECS: u64 = 30 * 24 * 60 * 60;

pub(crate) fn status(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut short = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "--short" => short = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(status_help())),
            other => return Err(format!("unknown argument '{other}'\n\n{}", status_help())),
        }
    }

    let context = super::context::collect(cwd)?;
    let output = if json_output {
        to_json(&context.json())?
    } else if short {
        context.short()
    } else {
        context.text()
    };
    Ok(FeatureResult::ok(output))
}

pub(crate) fn branch(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(branch_help())),
            other => return Err(format!("unknown argument '{other}'\n\n{}", branch_help())),
        }
    }

    let git = Git { cwd };
    git.root()?;
    let current = git
        .run(&["rev-parse", "--abbrev-ref", "HEAD"])
        .unwrap_or_default();
    let default = default_branch(&git);
    let merged: HashSet<String> = git
        .ok(&["branch", "--merged", &default, "--format=%(refname:short)"])
        .map(|output| output.lines().map(str::to_string).collect())
        .unwrap_or_default();
    let raw = git.run(&[
        "for-each-ref",
        "--format=%(refname:short)%09%(upstream:short)%09%(committerdate:unix)",
        "refs/heads",
    ])?;
    let now = unix_now();
    let mut branches = Vec::new();
    for line in raw.lines().take(200) {
        let mut fields = line.split('\t');
        let name = fields.next().unwrap_or("").to_string();
        if name.is_empty() {
            continue;
        }
        let upstream = fields.next().unwrap_or("").to_string();
        let last_commit = fields.next().and_then(|value| value.parse::<u64>().ok());
        let (ahead, behind) = if upstream.is_empty() {
            (0, 0)
        } else {
            match git.run(&[
                "rev-list",
                "--left-right",
                "--count",
                &format!("{name}...{upstream}"),
            ]) {
                Ok(value) => parse_counts(&value),
                Err(_) => (0, 0),
            }
        };
        let is_default = name == default;
        let is_current = name == current;
        let merged_flag = merged.contains(&name);
        let stale = !is_default
            && !is_current
            && last_commit.is_some_and(|stamp| now.saturating_sub(stamp) > STALE_AFTER_SECS);
        branches.push(json!({
            "name": name,
            "current": is_current,
            "default": is_default,
            "upstream": if upstream.is_empty() { Value::Null } else { Value::String(upstream) },
            "ahead": ahead,
            "behind": behind,
            "merged": merged_flag,
            "stale": stale,
            "last_commit_unix": last_commit,
        }));
    }

    let value = json!({
        "current": current,
        "default": default,
        "count": branches.len(),
        "branches": branches,
    });
    let output = if json_output {
        to_json(&value)?
    } else {
        let mut text = String::new();
        text.push_str(&format!("current: {current}\ndefault: {default}\n\n"));
        if branches.is_empty() {
            text.push_str("no local branches");
        } else {
            for branch in &branches {
                let name = branch["name"].as_str().unwrap_or("");
                let mut markers = String::new();
                if branch["current"].as_bool().unwrap_or(false) {
                    markers.push('*');
                }
                if branch["merged"].as_bool().unwrap_or(false) {
                    markers.push('m');
                }
                if branch["stale"].as_bool().unwrap_or(false) {
                    markers.push('s');
                }
                let ahead = branch["ahead"].as_u64().unwrap_or(0);
                let behind = branch["behind"].as_u64().unwrap_or(0);
                text.push_str(&format!(
                    "{name:<28} {markers:<4} +{ahead} -{behind}\n"
                ));
            }
            text.trim_end().to_string();
        }
        text
    };
    Ok(FeatureResult::ok(output))
}

pub(crate) fn tags(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(tags_help())),
            other => return Err(format!("unknown argument '{other}'\n\n{}", tags_help())),
        }
    }

    let git = Git { cwd };
    git.root()?;
    let raw = git.run(&[
        "for-each-ref",
        "--sort=-creatordate",
        "--format=%(refname:short)%09%(objectname:short)%09%(creatordate:unix)",
        "refs/tags",
    ])?;
    let mut tags = Vec::new();
    for line in raw.lines().take(500) {
        let mut fields = line.split('\t');
        let name = fields.next().unwrap_or("").to_string();
        if name.is_empty() {
            continue;
        }
        let commit = fields.next().unwrap_or("").to_string();
        let created = fields.next().and_then(|value| value.parse::<u64>().ok());
        tags.push(json!({
            "name": name,
            "commit": commit,
            "created_unix": created,
            "semver": is_semver(&name),
        }));
    }
    let latest = tags.first().cloned();
    let since_latest = match latest.as_ref().and_then(|tag| tag["name"].as_str()) {
        Some(tag) => git
            .ok(&["rev-list", "--count", &format!("{tag}..HEAD")])
            .and_then(|value| value.trim().parse::<u64>().ok()),
        None => git
            .ok(&["rev-list", "--count", "HEAD"])
            .and_then(|value| value.trim().parse::<u64>().ok()),
    };

    let value = json!({
        "count": tags.len(),
        "latest": latest.as_ref().map(|tag| tag["name"].clone()).unwrap_or(Value::Null),
        "commits_since_latest": since_latest,
        "tags": tags,
    });
    let output = if json_output {
        to_json(&value)?
    } else if tags.is_empty() {
        "no tags".to_string()
    } else {
        let mut text = String::new();
        let latest_name = value["latest"].as_str().unwrap_or("none");
        text.push_str(&format!(
            "tags: {}\nlatest: {latest_name}\ncommits since latest: {}\n\n",
            tags.len(),
            since_latest
                .map(|value| value.to_string())
                .unwrap_or_else(|| "unknown".to_string())
        ));
        for tag in &tags {
            let name = tag["name"].as_str().unwrap_or("");
            let semver = if tag["semver"].as_bool().unwrap_or(false) {
                "semver"
            } else {
                "other"
            };
            text.push_str(&format!("{name:<28} {semver}\n"));
        }
        text.trim_end().to_string()
    };
    Ok(FeatureResult::ok(output))
}

pub(crate) fn status_help() -> String {
    "Usage: xfetch dev git [status] [--json|--short]\n\nShow git repository context for the current project.\n\nOptions:\n  --json    Print a JSON object\n  --short   Print a one-line summary\n  -h, --help\n".to_string()
}

fn branch_help() -> String {
    "Usage: xfetch dev git branch [--json]\n\nList local branches with upstream, ahead/behind, merged and stale markers.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

fn tags_help() -> String {
    "Usage: xfetch dev git tags [--json]\n\nList tags, the latest tag and commits since it.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_semver() {
        assert!(is_semver("1.2.3"));
        assert!(is_semver("v1.2.3"));
        assert!(is_semver("1.2.3-rc.1"));
        assert!(is_semver("1.2.3+build.5"));
        assert!(!is_semver("1.2"));
        assert!(!is_semver("release"));
        assert!(!is_semver("1.2.3.4"));
    }
}
