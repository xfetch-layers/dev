use std::path::Path;

use serde_json::{Value, json};

use super::git::Git;
use super::status::{StatusCounts, parse_counts, parse_status};

#[derive(Debug, Clone)]
pub(crate) struct Context {
    pub repo: String,
    pub root: String,
    pub branch: String,
    pub commit: String,
    pub subject: String,
    pub status: StatusCounts,
    pub upstream: Option<String>,
    pub ahead: u64,
    pub behind: u64,
}

impl Context {
    pub(crate) fn json(&self) -> Value {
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

    pub(crate) fn text(&self) -> String {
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

    pub(crate) fn short(&self) -> String {
        let dirty = if self.status.dirty() { "*" } else { "" };
        let mut text = format!("{}@{} {}{dirty}", self.repo, self.branch, self.commit);
        if let Some(upstream) = &self.upstream {
            text.push_str(&format!(" {upstream} +{} -{}", self.ahead, self.behind));
        }
        text
    }
}

pub(crate) fn collect(cwd: Option<&str>) -> Result<Context, String> {
    let git = Git { cwd };
    let root = git.root()?;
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

#[cfg(test)]
mod tests {
    use super::*;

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
