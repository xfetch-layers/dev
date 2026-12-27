use std::process::Command;

mod executable;
mod resolve;
mod text;

use resolve::resolve_program;
use text::{bounded, lossy_trim};

pub(crate) use resolve::{command_exists, find_in_paths, path_directories};
pub(crate) use text::truncate;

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
