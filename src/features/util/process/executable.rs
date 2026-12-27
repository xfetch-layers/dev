use std::path::Path;

#[cfg(windows)]
pub(super) fn candidate_names(program: &str) -> Vec<String> {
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
pub(super) fn candidate_names(program: &str) -> Vec<String> {
    vec![program.to_string()]
}

pub(super) fn is_executable_file(path: &Path) -> bool {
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
