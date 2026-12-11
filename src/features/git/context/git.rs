use std::process::Command;

const MAX_TRACKED_FILES: usize = 20_000;

pub(crate) struct Git<'a> {
    pub cwd: Option<&'a str>,
}

impl Git<'_> {
    pub(crate) fn run(&self, args: &[&str]) -> Result<String, String> {
        let mut command = Command::new("git");
        command.args(args);
        if let Some(cwd) = self.cwd.filter(|value| !value.is_empty()) {
            command.current_dir(cwd);
        }
        let output = command
            .output()
            .map_err(|error| format!("cannot run git: {error}"))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
            let detail = if stderr.is_empty() { stdout } else { stderr };
            return Err(if detail.is_empty() {
                "git command failed".to_string()
            } else {
                detail
            });
        }
        Ok(String::from_utf8_lossy(&output.stdout)
            .trim_end()
            .to_string())
    }

    /// Run a git command and return success as a boolean instead of an error.
    pub(crate) fn ok(&self, args: &[&str]) -> Option<String> {
        self.run(args).ok().filter(|value| !value.is_empty())
    }

    pub(crate) fn tracked_files(&self) -> Result<Vec<String>, String> {
        let output = self.run(&["ls-files", "-z"])?;
        Ok(output
            .split('\0')
            .filter(|entry| !entry.is_empty())
            .take(MAX_TRACKED_FILES)
            .map(str::to_string)
            .collect())
    }

    pub(crate) fn root(&self) -> Result<String, String> {
        self.run(&["rev-parse", "--show-toplevel"])
            .map_err(|error| format!("not a git repository (or any parent): {error}"))
    }
}
