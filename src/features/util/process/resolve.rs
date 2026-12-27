use std::path::{Path, PathBuf};

use super::executable::{candidate_names, is_executable_file};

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
