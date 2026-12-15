use std::process::Command;

pub(crate) const MAX_CAPTURE_BYTES: usize = 96 * 1024;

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
