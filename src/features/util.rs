use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) const MAX_CAPTURE_BYTES: usize = 96 * 1024;
pub(crate) const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;

#[derive(Debug, Clone)]
pub(crate) struct Captured {
    pub stdout: String,
    pub stderr: String,
    pub success: bool,
}

pub(crate) fn run(program: &str, args: &[&str], cwd: Option<&str>) -> Result<Captured, String> {
    let mut command = Command::new(program);
    command.args(args);
    if let Some(cwd) = cwd.filter(|value| !value.is_empty()) {
        command.current_dir(cwd);
    }
    let output = command
        .output()
        .map_err(|error| format!("cannot run {program}: {error}"))?;
    Ok(Captured {
        stdout: bounded(&lossy_trim(&output.stdout)),
        stderr: bounded(&lossy_trim(&output.stderr)),
        success: output.status.success(),
    })
}

pub(crate) fn command_exists(program: &str) -> bool {
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path).any(|directory| directory.join(program).is_file())
}

fn lossy_trim(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).trim().to_string()
}

pub(crate) fn bounded(text: &str) -> String {
    truncate(text, MAX_CAPTURE_BYTES)
}

pub(crate) fn truncate(text: &str, max: usize) -> String {
    if text.len() <= max {
        return text.to_string();
    }
    let mut end = max;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}\n[truncated]", &text[..end])
}

pub(crate) fn resolve(cwd: Option<&str>, path: &str) -> PathBuf {
    let path = Path::new(path);
    if path.is_absolute() {
        return path.to_path_buf();
    }
    let base = cwd
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."));
    base.join(path)
}

pub(crate) fn project_root(cwd: Option<&str>) -> Result<PathBuf, String> {
    match cwd.filter(|value| !value.is_empty()) {
        Some(cwd) => Ok(PathBuf::from(cwd)),
        None => {
            std::env::current_dir().map_err(|error| format!("cannot read current dir: {error}"))
        }
    }
}

pub(crate) fn display_path(path: &Path) -> String {
    std::fs::canonicalize(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .display()
        .to_string()
}

pub(crate) fn read_text(path: &Path, limit: u64) -> Result<String, String> {
    let metadata = std::fs::metadata(path)
        .map_err(|error| format!("cannot read '{}': {error}", path.display()))?;
    if !metadata.is_file() {
        return Err(format!("'{}' is not a file", path.display()));
    }
    if metadata.len() > limit {
        return Err(format!(
            "'{}' exceeds the {} KiB limit",
            path.display(),
            limit / 1024
        ));
    }
    let bytes = std::fs::read(path)
        .map_err(|error| format!("cannot read '{}': {error}", path.display()))?;
    String::from_utf8(bytes).map_err(|_| format!("'{}' is not valid UTF-8", path.display()))
}

pub(crate) fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

pub(crate) fn file_name(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("")
        .to_string()
}

/// A toolchain version pinned by a project marker file.
pub(crate) struct Pinned {
    pub tool: String,
    pub expected: String,
    pub source: String,
}

pub(crate) fn pinned_toolchain(root: &Path) -> Vec<Pinned> {
    let mut pins = Vec::new();

    if let Ok(text) = std::fs::read_to_string(root.join("rust-toolchain.toml"))
        && let Some(value) = parse_toml(&text)
        && let Some(channel) = value
            .get("toolchain")
            .and_then(|toolchain| toolchain.get("channel"))
            .and_then(toml::Value::as_str)
    {
        pins.push(Pinned {
            tool: "rust".to_string(),
            expected: channel.to_string(),
            source: "rust-toolchain.toml".to_string(),
        });
    } else if let Ok(text) = std::fs::read_to_string(root.join("rust-toolchain"))
        && let Some(line) = text.lines().map(str::trim).find(|line| !line.is_empty())
    {
        pins.push(Pinned {
            tool: "rust".to_string(),
            expected: line.to_string(),
            source: "rust-toolchain".to_string(),
        });
    }

    for (file, tool) in [
        (".nvmrc", "node"),
        (".node-version", "node"),
        (".python-version", "python"),
        (".ruby-version", "ruby"),
    ] {
        if let Ok(text) = std::fs::read_to_string(root.join(file))
            && let Some(line) = text.lines().map(str::trim).find(|line| !line.is_empty())
        {
            pins.push(Pinned {
                tool: tool.to_string(),
                expected: line.to_string(),
                source: file.to_string(),
            });
        }
    }

    if let Ok(text) = std::fs::read_to_string(root.join(".tool-versions")) {
        for line in text.lines() {
            let mut parts = line.split_whitespace();
            let (Some(plugin), Some(version)) = (parts.next(), parts.next()) else {
                continue;
            };
            if plugin.starts_with('#') {
                continue;
            }
            let tool = match plugin {
                "nodejs" => "node",
                "python" => "python",
                "golang" => "go",
                "ruby" => "ruby",
                "rust" => "rust",
                _ => "other",
            }
            .to_string();
            pins.push(Pinned {
                tool,
                expected: version.to_string(),
                source: ".tool-versions".to_string(),
            });
        }
    }

    if let Ok(text) = std::fs::read_to_string(root.join("go.mod"))
        && let Some(version) = text
            .lines()
            .find_map(|line| line.trim().strip_prefix("go "))
    {
        pins.push(Pinned {
            tool: "go".to_string(),
            expected: version.trim().to_string(),
            source: "go.mod".to_string(),
        });
    }

    if let Ok(text) = std::fs::read_to_string(root.join("package.json"))
        && let Ok(value) = serde_json::from_str::<serde_json::Value>(&text)
        && let Some(node) = value
            .get("engines")
            .and_then(|engines| engines.get("node"))
            .and_then(serde_json::Value::as_str)
    {
        pins.push(Pinned {
            tool: "node".to_string(),
            expected: node.to_string(),
            source: "package.json".to_string(),
        });
    }

    pins
}

pub(crate) fn tool_version(tool: &str) -> Option<String> {
    let (program, args): (&str, &[&str]) = match tool {
        "rust" => ("rustc", &["--version"]),
        "node" => ("node", &["--version"]),
        "python" => ("python3", &["--version"]),
        "ruby" => ("ruby", &["--version"]),
        "go" => ("go", &["version"]),
        _ => return None,
    };
    let captured = run(program, args, None).ok()?;
    let text = if captured.stdout.is_empty() {
        captured.stderr
    } else {
        captured.stdout
    };
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_string)
}

pub(crate) fn version_matches(installed: &str, expected: &str) -> bool {
    let expected = expected.trim().trim_start_matches('v').to_ascii_lowercase();
    if expected.is_empty() {
        return false;
    }
    let installed = installed.to_ascii_lowercase();
    installed.contains(&expected)
        || expected
            .split(|c: char| !c.is_ascii_digit() && c != '.')
            .filter(|part| !part.is_empty())
            .any(|part| installed.contains(part))
}

pub(crate) fn parse_toml(text: &str) -> Option<toml::Value> {
    toml::from_str(text).ok()
}

pub(crate) fn is_semver(value: &str) -> bool {
    let value = value.trim_start_matches('v');
    let value = value.split('+').next().unwrap_or(value);
    let (core, pre) = match value.split_once('-') {
        Some((core, pre)) => (core, Some(pre)),
        None => (value, None),
    };
    let mut parts = core.split('.');
    let (Some(major), Some(minor), Some(patch)) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    if parts.next().is_some() {
        return false;
    }
    if !(is_number(major) && is_number(minor) && is_number(patch)) {
        return false;
    }
    match pre {
        Some(pre) => {
            !pre.is_empty()
                && pre.split('.').all(|part| {
                    !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                })
        }
        None => true,
    }
}

fn is_number(value: &str) -> bool {
    !value.is_empty() && value.chars().all(|c| c.is_ascii_digit())
}
