use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

use xfetch_layer_api::LayerCommand;

use super::feature::Feature;
use super::{FeatureResult, to_json};

const USAGE: &str = "xfetch dev git [--json|--short]";

fn execute(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut short = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "--short" => short = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(help())),
            other => return Err(format!("unknown argument '{other}'\n\n{}", help())),
        }
    }

    let context = collect(cwd)?;
    let output = if json_output {
        to_json(&context.json())?
    } else if short {
        context.short()
    } else {
        context.text()
    };
    Ok(FeatureResult::ok(output))
}

pub(crate) struct GitFeature;

pub(crate) static FEATURE: GitFeature = GitFeature;

impl Feature for GitFeature {
    fn name(&self) -> &'static str {
        "git"
    }

    fn summary(&self) -> &'static str {
        "Repository branch, commit, status and upstream"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "dev git".to_string(),
            description: "Show repository context".to_string(),
            usage: "xfetch dev git [--json|--short]".to_string(),
        }
    }
}
fn help() -> String {
    format!(
        "Usage: {USAGE}\n\nShow git repository context for the current project.\n\nOptions:\n  --json    Print a JSON object\n  --short   Print a one-line summary\n  -h, --help\n"
    )
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct StatusCounts {
    staged: usize,
    modified: usize,
    untracked: usize,
    conflicted: usize,
}

impl StatusCounts {
    fn dirty(&self) -> bool {
        self.staged + self.modified + self.untracked + self.conflicted > 0
    }
}

#[derive(Debug, Clone)]
struct Context {
    repo: String,
    root: String,
    branch: String,
    commit: String,
    subject: String,
    status: StatusCounts,
    upstream: Option<String>,
    ahead: u64,
    behind: u64,
}

impl Context {
    fn json(&self) -> Value {
        json!({
            "repo": self.repo,
            "root": self.root,
            "branch": self.branch,
            "commit": self.commit,
            "subject": self.subject,
            "dirty": self.status.dirty(),
            "staged": self.status.staged,
            "modified": self.status.modified,
            "untracked": self.status.untracked,
            "conflicted": self.status.conflicted,
            "upstream": self.upstream,
            "ahead": self.ahead,
            "behind": self.behind,
        })
    }

    fn text(&self) -> String {
        let status = if self.status.dirty() {
            format!(
                "dirty (staged {}, modified {}, untracked {}, conflicts {})",
                self.status.staged,
                self.status.modified,
                self.status.untracked,
                self.status.conflicted
            )
        } else {
            "clean".to_string()
        };
        let upstream = match &self.upstream {
            Some(upstream) => format!(
                "{} (ahead {}, behind {})",
                upstream, self.ahead, self.behind
            ),
            None => "none".to_string(),
        };
        let commit = if self.subject.is_empty() {
            self.commit.clone()
        } else {
            format!("{} {}", self.commit, self.subject)
        };
        format!(
            "repo: {}\nroot: {}\nbranch: {}\ncommit: {}\nstatus: {}\nupstream: {}",
            self.repo, self.root, self.branch, commit, status, upstream
        )
    }

    fn short(&self) -> String {
        let dirty = if self.status.dirty() { "*" } else { "" };
        let mut text = format!("{}@{} {}{dirty}", self.repo, self.branch, self.commit);
        if let Some(upstream) = &self.upstream {
            text.push_str(&format!(" {upstream} +{} -{}", self.ahead, self.behind));
        }
        text
    }
}

struct Git<'a> {
    cwd: Option<&'a str>,
}

impl Git<'_> {
    fn run(&self, args: &[&str]) -> Result<String, String> {
        let mut command = Command::new("git");
        command.args(args);
        if let Some(cwd) = self.cwd {
            command.current_dir(cwd);
        }
        let output = command
            .output()
            .map_err(|err| format!("cannot run git: {err}"))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
            let detail = if stderr.is_empty() { stdout } else { stderr };
            return Err(if detail.is_empty() {
                "git command failed".to_string()
            } else {
                detail
            });
        }
        Ok(String::from_utf8_lossy(&output.stdout)
            .trim_end()
            .to_string())
    }
}

fn collect(cwd: Option<&str>) -> Result<Context, String> {
    let git = Git { cwd };
    let root = git
        .run(&["rev-parse", "--show-toplevel"])
        .map_err(|err| format!("not a git repository (or any parent): {err}"))?;
    if root.is_empty() {
        return Err("not a git repository (or any parent)".to_string());
    }
    let repo = Path::new(&root)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("repository")
        .to_string();
    let branch = git
        .run(&["rev-parse", "--abbrev-ref", "HEAD"])
        .unwrap_or_else(|_| "HEAD".to_string());
    let log = git
        .run(&["log", "-1", "--pretty=%h%x00%s"])
        .unwrap_or_default();
    let (commit, subject) = match log.split_once('\0') {
        Some((commit, subject)) => (commit.to_string(), subject.to_string()),
        None => (log, String::new()),
    };
    let status = git
        .run(&["status", "--porcelain=v1"])
        .map(|output| parse_status(&output))
        .unwrap_or_default();
    let upstream = git
        .run(&["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"])
        .ok()
        .filter(|value| !value.is_empty());
    let (ahead, behind) = match &upstream {
        Some(upstream) => git
            .run(&[
                "rev-list",
                "--left-right",
                "--count",
                &format!("HEAD...{upstream}"),
            ])
            .map(|value| parse_counts(&value))
            .unwrap_or_default(),
        None => (0, 0),
    };

    Ok(Context {
        repo,
        root,
        branch,
        commit,
        subject,
        status,
        upstream,
        ahead,
        behind,
    })
}

fn parse_status(output: &str) -> StatusCounts {
    let mut counts = StatusCounts::default();
    for line in output.lines() {
        let Some(bytes) = line.as_bytes().get(0..2) else {
            continue;
        };
        let x = bytes[0] as char;
        let y = bytes[1] as char;
        if x == '?' && y == '?' {
            counts.untracked += 1;
            continue;
        }
        if matches!((x, y), ('U', _) | (_, 'U') | ('A', 'A') | ('D', 'D')) {
            counts.conflicted += 1;
            continue;
        }
        if x != ' ' {
            counts.staged += 1;
        }
        if y != ' ' {
            counts.modified += 1;
        }
    }
    counts
}

fn parse_counts(output: &str) -> (u64, u64) {
    let mut parts = output.split_whitespace();
    let ahead = parts
        .next()
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    let behind = parts
        .next()
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    (ahead, behind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_status_entries() {
        let counts = parse_status("M  staged\n M modified\n?? new\nUU conflict\nA  added\n");
        assert_eq!(
            counts,
            StatusCounts {
                staged: 2,
                modified: 1,
                untracked: 1,
                conflicted: 1,
            }
        );
    }

    #[test]
    fn parses_upstream_counts() {
        assert_eq!(parse_counts("2\t3"), (2, 3));
        assert_eq!(parse_counts(""), (0, 0));
    }

    #[test]
    fn short_summary_marks_dirty_repositories() {
        let context = Context {
            repo: "xfetch".to_string(),
            root: "/tmp/xfetch".to_string(),
            branch: "main".to_string(),
            commit: "abc1234".to_string(),
            subject: "subject".to_string(),
            status: StatusCounts {
                modified: 1,
                ..StatusCounts::default()
            },
            upstream: Some("origin/main".to_string()),
            ahead: 1,
            behind: 2,
        };
        assert_eq!(context.short(), "xfetch@main abc1234* origin/main +1 -2");
    }
}
