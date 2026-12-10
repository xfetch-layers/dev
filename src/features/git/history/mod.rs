use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use crate::features::FeatureResult;

use super::context::{Git, latest_tag};
use super::super::to_json;

const MAX_COMMITS: usize = 500;

pub(crate) fn since(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut reference = None;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(since_help())),
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{}", since_help()));
            }
            value => {
                if reference.is_some() {
                    return Err(format!("only one reference is accepted\n\n{}", since_help()));
                }
                reference = Some(value.to_string());
            }
        }
    }

    let git = Git { cwd };
    git.root()?;
    let reference = reference
        .or_else(|| latest_tag(&git))
        .unwrap_or_else(|| "HEAD~10".to_string());
    let range = format!("{reference}..HEAD");
    let commits = git
        .run(&["rev-list", "--count", &range])
        .map_err(|error| format!("invalid reference '{reference}': {error}"))?
        .trim()
        .parse::<u64>()
        .unwrap_or(0);
    let files = git
        .ok(&["diff", "--name-only", &range])
        .map(|output| output.lines().filter(|line| !line.is_empty()).count())
        .unwrap_or(0);
    let authors: Vec<Value> = git
        .ok(&["shortlog", "-sn", &range])
        .map(|output| {
            output
                .lines()
                .take(20)
                .filter_map(|line| {
                    let line = line.trim_start();
                    let (count, name) = line.split_once('\t').or_else(|| {
                        let mut parts = line.splitn(2, char::is_whitespace);
                        Some((parts.next()?, parts.next()?.trim()))
                    })?;
                    Some(json!({
                        "commits": count.trim().parse::<u64>().unwrap_or(0),
                        "author": name.trim(),
                    }))
                })
                .collect()
        })
        .unwrap_or_default();

    let value = json!({
        "from": reference,
        "range": range,
        "commits": commits,
        "files_changed": files,
        "authors": authors,
    });
    let output = if json_output {
        to_json(&value)?
    } else {
        let mut text = format!(
            "range: {range}\ncommits: {commits}\nfiles changed: {files}\n",
        );
        if authors.is_empty() {
            text.push_str("authors: none");
        } else {
            text.push_str("authors:\n");
            for author in &authors {
                text.push_str(&format!(
                    "  {} {}\n",
                    author["commits"].as_u64().unwrap_or(0),
                    author["author"].as_str().unwrap_or("")
                ));
            }
            text.truncate(text.trim_end().len());
        }
        text
    };
    Ok(FeatureResult::ok(output))
}

pub(crate) fn stash(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(stash_help())),
            other => return Err(format!("unknown argument '{other}'\n\n{}", stash_help())),
        }
    }

    let git = Git { cwd };
    git.root()?;
    let raw = git
        .ok(&["stash", "list", "--format=%gd%x00%gs%x00%cr"])
        .unwrap_or_default();
    let entries: Vec<Value> = raw
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            let mut fields = line.split('\0');
            json!({
                "ref": fields.next().unwrap_or(""),
                "message": fields.next().unwrap_or(""),
                "date": fields.next().unwrap_or(""),
            })
        })
        .collect();

    let value = json!({ "count": entries.len(), "entries": entries });
    let output = if json_output {
        to_json(&value)?
    } else if entries.is_empty() {
        "no stashes".to_string()
    } else {
        let mut text = format!("stashes: {}\n", entries.len());
        for entry in &entries {
            text.push_str(&format!(
                "{}  {}  ({})\n",
                entry["ref"].as_str().unwrap_or(""),
                entry["message"].as_str().unwrap_or(""),
                entry["date"].as_str().unwrap_or("")
            ));
        }
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}

pub(crate) fn changelog(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut reference = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(changelog_help())),
            "--since" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err(format!("--since needs a value\n\n{}", changelog_help()));
                };
                reference = Some(value.clone());
            }
            value if value.starts_with("--since=") => {
                reference = Some(value["--since=".len()..].to_string());
            }
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{}", changelog_help()));
            }
            value => reference = Some(value.to_string()),
        }
        index += 1;
    }

    let git = Git { cwd };
    git.root()?;
    let reference = reference.or_else(|| latest_tag(&git));
    let range = match &reference {
        Some(reference) => format!("{reference}..HEAD"),
        None => "HEAD".to_string(),
    };
    let raw = git.run(&[
        "log",
        &range,
        "-n",
        &MAX_COMMITS.to_string(),
        "--pretty=%h%x00%s%x00%an",
    ])?;

    let mut groups: BTreeMap<&'static str, Vec<Value>> = BTreeMap::new();
    let mut total = 0;
    for line in raw.lines().filter(|line| !line.is_empty()) {
        let mut fields = line.split('\0');
        let hash = fields.next().unwrap_or("").to_string();
        let subject = fields.next().unwrap_or("").to_string();
        let author = fields.next().unwrap_or("").to_string();
        let kind = classify(&subject);
        groups.entry(kind).or_default().push(json!({
            "hash": hash,
            "subject": subject,
            "author": author,
        }));
        total += 1;
    }

    let mut groups_value = Map::new();
    for (kind, commits) in &groups {
        groups_value.insert((*kind).to_string(), Value::Array(commits.clone()));
    }
    let value = json!({
        "from": reference,
        "range": range,
        "commits": total,
        "groups": Value::Object(groups_value),
    });

    if json_output {
        return Ok(FeatureResult::ok(to_json(&value)?));
    }

    let mut text = format!(
        "# Changelog draft\n\nRange: {range} ({total} commits)\n",
    );
    if total == 0 {
        text.push_str("\nNo commits in range.\n");
    }
    for (kind, commits) in &groups {
        text.push_str(&format!("\n## {}\n\n", heading(kind)));
        for commit in commits {
            text.push_str(&format!(
                "- {} ({}, {})\n",
                commit["subject"].as_str().unwrap_or(""),
                commit["author"].as_str().unwrap_or(""),
                commit["hash"].as_str().unwrap_or("")
            ));
        }
    }
    Ok(FeatureResult::ok(text))
}

const KNOWN_TYPES: &[&str] = &[
    "feat", "fix", "docs", "style", "refactor", "perf", "test", "build", "ci", "chore", "revert",
];

pub(crate) fn classify(subject: &str) -> &'static str {
    let Some((header, _)) = subject.split_once(": ") else {
        return "other";
    };
    let header = header.trim_end_matches('!');
    let kind = header.split('(').next().unwrap_or(header).trim();
    KNOWN_TYPES
        .iter()
        .find(|known| known.eq_ignore_ascii_case(kind))
        .copied()
        .unwrap_or("other")
}

fn heading(kind: &str) -> &'static str {
    match kind {
        "feat" => "Features",
        "fix" => "Bug fixes",
        "docs" => "Documentation",
        "style" => "Style",
        "refactor" => "Refactors",
        "perf" => "Performance",
        "test" => "Tests",
        "build" => "Build",
        "ci" => "CI",
        "chore" => "Chores",
        "revert" => "Reverts",
        _ => "Other changes",
    }
}

pub(crate) fn since_help() -> String {
    "Usage: xfetch dev git since [<ref>] [--json]\n\nSummarise commits, files and authors since a reference (default: latest tag).\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

fn stash_help() -> String {
    "Usage: xfetch dev git stash [--json]\n\nList stash entries without printing diffs.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

fn changelog_help() -> String {
    "Usage: xfetch dev git changelog [--since <ref>] [--json]\n\nDraft a changelog from git history grouped by conventional commit type.\n\nOptions:\n  --since <ref>  Reference to start from (default: latest tag)\n  --json         Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_conventional_commits() {
        assert_eq!(classify("feat(cli): add summary"), "feat");
        assert_eq!(classify("fix: crash"), "fix");
        assert_eq!(classify("fix!: breaking"), "fix");
        assert_eq!(classify("update readme"), "other");
        assert_eq!(classify("chore: bump"), "chore");
    }
}
