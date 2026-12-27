use crate::features::util;

pub(crate) const TOOLS: &[(&str, &[&str])] = &[
    ("rustc", &["--version"]),
    ("cargo", &["--version"]),
    ("git", &["--version"]),
    ("node", &["--version"]),
    ("npm", &["--version"]),
    ("pnpm", &["--version"]),
    ("yarn", &["--version"]),
    ("python3", &["--version"]),
    ("pip3", &["--version"]),
    ("go", &["version"]),
    ("java", &["-version"]),
    ("docker", &["--version"]),
    ("make", &["--version"]),
    ("cmake", &["--version"]),
    ("bun", &["--version"]),
    ("deno", &["--version"]),
    ("uv", &["--version"]),
    ("rustup", &["--version"]),
    ("terraform", &["version"]),
    ("kubectl", &["version", "--client"]),
    ("helm", &["version", "--short"]),
    ("podman", &["--version"]),
    ("just", &["--version"]),
    ("task", &["--version"]),
    ("shellcheck", &["--version"]),
];

pub(crate) fn collect() -> Vec<(String, Option<String>)> {
    TOOLS
        .iter()
        .map(|(name, args)| ((*name).to_string(), version(name, args)))
        .collect()
}

fn version(name: &str, args: &[&str]) -> Option<String> {
    for candidate in candidates(name) {
        let Ok(captured) = util::run(&candidate, args, None) else {
            continue;
        };
        if let Some(version) =
            version_from_output(captured.success, &captured.stdout, &captured.stderr)
        {
            return Some(version);
        }
    }
    None
}

pub(super) fn candidates(name: &str) -> Vec<String> {
    #[cfg(windows)]
    if name == "python3" {
        return vec![name.to_string(), "python".to_string(), "py".to_string()];
    }
    vec![name.to_string()]
}

pub(super) fn version_from_output(
    success: bool,
    stdout: &str,
    stderr: &str,
) -> Option<String> {
    if !success {
        return None;
    }
    stdout
        .lines()
        .chain(stderr.lines())
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_string)
}
