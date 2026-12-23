use std::path::{Path, PathBuf};
use std::process::Command;

pub(crate) const MAX_CAPTURE_BYTES: usize = 96 * 1024;

#[derive(Debug, Clone)]
pub(crate) struct Captured {
    pub stdout: String,
    pub stderr: String,
    pub success: bool,
}

pub(crate) fn run(program: &str, args: &[&str], cwd: Option<&str>) -> Result<Captured, String> {
    let mut command = command_for(program);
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

fn command_for(program: &str) -> Command {
    match resolve_program(program) {
        Some(path) => Command::new(path),
        None => Command::new(program),
    }
}

pub(crate) fn command_exists(program: &str) -> bool {
    resolve_program(program).is_some()
}

pub(crate) fn resolve_program(program: &str) -> Option<PathBuf> {
    let path = Path::new(program);
    if program.contains('/') || program.contains('\\') || path.is_absolute() {
        return candidate_names(program)
            .into_iter()
            .map(PathBuf::from)
            .find(|candidate| is_executable_file(candidate));
    }
    find_in_paths(program, &path_directories())
        .into_iter()
        .next()
}

pub(crate) fn path_directories() -> Vec<PathBuf> {
    std::env::var_os("PATH")
        .map(|path| std::env::split_paths(&path).collect())
        .unwrap_or_default()
}

pub(crate) fn find_in_paths(program: &str, directories: &[PathBuf]) -> Vec<PathBuf> {
    let names = candidate_names(program);
    let mut found: Vec<PathBuf> = Vec::new();
    for directory in directories {
        let Some(candidate) = names
            .iter()
            .map(|name| directory.join(name))
            .find(|candidate| is_executable_file(candidate))
        else {
            continue;
        };
        if !found.contains(&candidate) {
            found.push(candidate);
        }
    }
    found
}

#[cfg(windows)]
fn candidate_names(program: &str) -> Vec<String> {
    if Path::new(program).extension().is_some() {
        return vec![program.to_string()];
    }
    let pathext = std::env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".to_string());
    let mut names: Vec<String> = pathext
        .split(';')
        .map(str::trim)
        .filter(|extension| !extension.is_empty())
        .map(|extension| {
            let extension = extension.to_ascii_lowercase();
            if extension.starts_with('.') {
                format!("{program}{extension}")
            } else {
                format!("{program}.{extension}")
            }
        })
        .collect();
    if names.is_empty() {
        names.push(program.to_string());
    }
    names
}

#[cfg(not(windows))]
fn candidate_names(program: &str) -> Vec<String> {
    vec![program.to_string()]
}

fn is_executable_file(path: &Path) -> bool {
    let Ok(metadata) = std::fs::metadata(path) else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        metadata.is_file()
    }
}

fn lossy_trim(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).trim().to_string()
}

fn bounded(text: &str) -> String {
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
