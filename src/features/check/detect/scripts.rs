use std::path::Path;

use super::Detected;

pub(super) fn detect(root: &Path, commands: &mut Vec<Detected>) {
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
