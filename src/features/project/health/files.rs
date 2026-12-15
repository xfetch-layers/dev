use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn find_readme(root: &Path) -> Option<PathBuf> {
    find_named(root, |name| {
        let lower = name.to_ascii_lowercase();
        lower.starts_with("readme")
            && matches!(
                Path::new(name).extension().and_then(|ext| ext.to_str()),
                Some("md") | Some("markdown") | Some("rst") | Some("txt") | None
            )
    })
}

pub(crate) fn find_license(root: &Path) -> Option<PathBuf> {
    find_named(root, |name| {
        let upper = name.to_ascii_uppercase();
        upper.starts_with("LICENSE") || upper.starts_with("LICENCE") || upper.starts_with("COPYING")
    })
}

fn find_named(root: &Path, predicate: impl Fn(&str) -> bool) -> Option<PathBuf> {
    let entries = fs::read_dir(root).ok()?;
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file()
            && let Some(name) = path.file_name().and_then(|name| name.to_str())
            && predicate(name)
        {
            found.push(path);
        }
    }
    found.sort();
    found.into_iter().next()
}

pub(crate) fn ci_files(root: &Path) -> Vec<String> {
    let mut files = Vec::new();
    for candidate in [
        ".gitlab-ci.yml",
        ".circleci/config.yml",
        "azure-pipelines.yml",
        "Jenkinsfile",
        ".travis.yml",
        "bitbucket-pipelines.yml",
        ".drone.yml",
    ] {
        if root.join(candidate).is_file() {
            files.push(candidate.to_string());
        }
    }
    if let Ok(entries) = fs::read_dir(root.join(".github/workflows")) {
        for entry in entries.flatten() {
            let path = entry.path();
            if let Some(name) = path.file_name().and_then(|name| name.to_str())
                && (name.ends_with(".yml") || name.ends_with(".yaml"))
            {
                files.push(format!(".github/workflows/{name}"));
            }
        }
    }
    files.sort();
    files
}

pub(crate) fn lockfiles(root: &Path) -> Vec<String> {
    let mut files = Vec::new();
    for candidate in [
        "Cargo.lock",
        "package-lock.json",
        "pnpm-lock.yaml",
        "yarn.lock",
        "bun.lockb",
        "bun.lock",
        "poetry.lock",
        "uv.lock",
        "Pipfile.lock",
        "go.sum",
        "Gemfile.lock",
        "composer.lock",
    ] {
        if root.join(candidate).is_file() {
            files.push(candidate.to_string());
        }
    }
    files
}
