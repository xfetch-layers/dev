use std::path::Path;

use serde_json::Value;

use crate::features::util;

#[derive(Debug, Clone)]
pub(super) struct Detected {
    pub(super) label: String,
    pub(super) program: String,
    pub(super) args: Vec<String>,
}

pub(super) fn detect(root: &Path) -> Vec<Detected> {
    let mut commands = Vec::new();
    if root.join("Cargo.toml").is_file() {
        commands.push(Detected {
            label: "cargo fmt".to_string(),
            program: "cargo".to_string(),
            args: vec!["fmt".into(), "--all".into(), "--".into(), "--check".into()],
        });
        commands.push(Detected {
            label: "cargo clippy".to_string(),
            program: "cargo".to_string(),
            args: vec![
                "clippy".into(),
                "--all-targets".into(),
                "--".into(),
                "-D".into(),
                "warnings".into(),
            ],
        });
        commands.push(Detected {
            label: "cargo test".to_string(),
            program: "cargo".to_string(),
            args: vec!["test".into()],
        });
    }

    if let Ok(text) = std::fs::read_to_string(root.join("package.json"))
        && let Ok(value) = serde_json::from_str::<Value>(&text)
        && let Some(scripts) = value.get("scripts").and_then(Value::as_object)
    {
        let manager = if root.join("pnpm-lock.yaml").is_file() {
            "pnpm"
        } else if root.join("yarn.lock").is_file() {
            "yarn"
        } else if root.join("bun.lockb").is_file() || root.join("bun.lock").is_file() {
            "bun"
        } else {
            "npm"
        };
        for script in ["lint", "typecheck", "test", "build"] {
            if scripts.contains_key(script) {
                commands.push(Detected {
                    label: format!("{manager} {script}"),
                    program: manager.to_string(),
                    args: vec!["run".into(), script.into()],
                });
            }
        }
    }

    if let Ok(text) = std::fs::read_to_string(root.join("pyproject.toml"))
        && let Some(value) = util::parse_toml(&text)
    {
        if value
            .get("tool")
            .and_then(|tool| tool.get("ruff"))
            .is_some()
        {
            commands.push(Detected {
                label: "ruff".to_string(),
                program: "ruff".to_string(),
                args: vec!["check".into(), ".".into()],
            });
        }
        if value
            .get("tool")
            .and_then(|tool| tool.get("pytest"))
            .is_some()
        {
            commands.push(Detected {
                label: "pytest".to_string(),
                program: "pytest".to_string(),
                args: Vec::new(),
            });
        }
    }

    if let Ok(text) = std::fs::read_to_string(root.join("Makefile"))
        && text.lines().any(|line| line.trim_start().starts_with("check:"))
    {
        commands.push(Detected {
            label: "make check".to_string(),
            program: "make".to_string(),
            args: vec!["check".into()],
        });
    }

    if root.join("go.mod").is_file() {
        commands.push(Detected {
            label: "gofmt".to_string(),
            program: "gofmt".to_string(),
            args: vec!["-l".into(), ".".into()],
        });
        commands.push(Detected {
            label: "go vet".to_string(),
            program: "go".to_string(),
            args: vec!["vet".into(), "./...".into()],
        });
        commands.push(Detected {
            label: "go test".to_string(),
            program: "go".to_string(),
            args: vec!["test".into(), "./...".into()],
        });
    }

    for justfile in ["Justfile", "justfile", ".justfile"] {
        if let Ok(text) = std::fs::read_to_string(root.join(justfile))
            && defines_recipe(&text, "check")
        {
            commands.push(Detected {
                label: "just check".to_string(),
                program: "just".to_string(),
                args: vec!["check".into()],
            });
            break;
        }
    }

    for taskfile in ["Taskfile.yml", "Taskfile.yaml", "taskfile.yml", "taskfile.yaml"] {
        if let Ok(text) = std::fs::read_to_string(root.join(taskfile))
            && defines_task(&text, "check")
        {
            commands.push(Detected {
                label: "task check".to_string(),
                program: "task".to_string(),
                args: vec!["check".into()],
            });
            break;
        }
    }

    if root.join("build.gradle").is_file() || root.join("build.gradle.kts").is_file() {
        commands.push(Detected {
            label: "gradle check".to_string(),
            program: "gradle".to_string(),
            args: vec!["check".into()],
        });
    }
    if root.join("pom.xml").is_file() {
        commands.push(Detected {
            label: "mvn test".to_string(),
            program: "mvn".to_string(),
            args: vec!["test".into()],
        });
    }
    if root.join("CMakeLists.txt").is_file()
        && root.join("build").join("CMakeCache.txt").is_file()
    {
        commands.push(Detected {
            label: "cmake --build build".to_string(),
            program: "cmake".to_string(),
            args: vec!["--build".into(), "build".into()],
        });
    }
    commands
}

fn defines_recipe(text: &str, name: &str) -> bool {
    text.lines().any(|line| {
        let line = line.trim_end();
        let Some(rest) = line.strip_prefix(name) else {
            return false;
        };
        (rest.starts_with(':') || rest.starts_with(' ')) && rest.contains(':')
    })
}

fn defines_task(text: &str, name: &str) -> bool {
    let prefix = format!("{name}:");
    text.lines()
        .any(|line| line.trim_start().starts_with(&prefix))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "xfetch-dev-check-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|time| time.as_nanos())
                .unwrap_or(0)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn detects_additional_ecosystems() {
        let dir = temp_dir("ecosystems");
        std::fs::write(dir.join("go.mod"), "module demo\n").unwrap();
        std::fs::write(dir.join("Justfile"), "check:\n\tcargo test\n").unwrap();
        std::fs::write(dir.join("Taskfile.yml"), "tasks:\n  check:\n    cmds: []\n").unwrap();
        std::fs::write(dir.join("pom.xml"), "<project/>\n").unwrap();
        std::fs::write(dir.join("CMakeLists.txt"), "project(demo)\n").unwrap();
        std::fs::create_dir_all(dir.join("build")).unwrap();
        std::fs::write(dir.join("build/CMakeCache.txt"), "").unwrap();

        let labels: Vec<String> = detect(&dir).into_iter().map(|entry| entry.label).collect();
        for expected in [
            "gofmt",
            "go vet",
            "go test",
            "just check",
            "task check",
            "mvn test",
            "cmake --build build",
        ] {
            assert!(labels.iter().any(|label| label == expected), "{labels:?}");
        }
        let _ = std::fs::remove_dir_all(dir);
    }
}
