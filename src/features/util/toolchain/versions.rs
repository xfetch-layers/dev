use crate::features::util::process::run;

pub(crate) fn tool_version(tool: &str) -> Option<String> {
    let (program, args): (&str, &[&str]) = match tool {
        "rust" => ("rustc", &["--version"]),
        "node" => ("node", &["--version"]),
        "python" => ("python3", &["--version"]),
        "ruby" => ("ruby", &["--version"]),
        "go" => ("go", &["version"]),
        _ => return None,
    };
    let captured = run(program, args, None)
        .ok()
        .filter(|captured| captured.success);
    #[cfg(windows)]
    let captured = captured.or_else(|| {
        if tool == "python" {
            run("python", args, None)
                .ok()
                .filter(|captured| captured.success)
        } else {
            None
        }
    });
    let captured = captured?;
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
