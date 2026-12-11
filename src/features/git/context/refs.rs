use super::git::Git;

pub(crate) fn default_branch(git: &Git) -> String {
    if let Some(remote) = git.ok(&["symbolic-ref", "--short", "refs/remotes/origin/HEAD"])
        && let Some(name) = remote.rsplit('/').next()
        && !name.is_empty()
    {
        return name.to_string();
    }
    for candidate in ["main", "master"] {
        if git
            .ok(&[
                "rev-parse",
                "--verify",
                "--quiet",
                &format!("refs/heads/{candidate}"),
            ])
            .is_some()
        {
            return candidate.to_string();
        }
    }
    git.run(&["rev-parse", "--abbrev-ref", "HEAD"])
        .unwrap_or_else(|_| "HEAD".to_string())
}

pub(crate) fn latest_tag(git: &Git) -> Option<String> {
    git.ok(&[
        "for-each-ref",
        "--sort=-creatordate",
        "--count=1",
        "--format=%(refname:short)",
        "refs/tags",
    ])
}
