use std::io::Read;
use std::path::Path;

use crate::features::util;

use super::super::walk::relative_path;
use super::types::ScriptType;

const MAX_SHEBANG_BYTES: usize = 256;
const MAX_SHEBANG_DISPLAY: usize = 120;

pub(super) struct Detected {
    pub(super) name: String,
    pub(super) path: String,
    pub(super) kind: ScriptType,
    pub(super) interpreter: Option<String>,
}

pub(super) fn detect(root: &Path, path: &Path) -> Option<Detected> {
    let name = util::file_name(path);
    let relative = relative_path(root, path);

    let by_name = match name.as_str() {
        "Rakefile" | "Gemfile" => Some(ScriptType::Ruby),
        _ => None,
    };

    let (kind, interpreter) = if let Some(kind) = by_name {
        (kind, None)
    } else {
        let extension = path
            .extension()
            .and_then(|value| value.to_str())
            .map(|value| value.to_ascii_lowercase());
        match extension.as_deref().and_then(ScriptType::from_extension) {
            Some(kind) => (kind, None),
            None => {
                let line = shebang(path)?;
                let kind = interpreter_type(&line).unwrap_or(ScriptType::Other);
                (kind, Some(line))
            }
        }
    };

    Some(Detected {
        name,
        path: relative,
        kind,
        interpreter,
    })
}

fn shebang(path: &Path) -> Option<String> {
    let mut file = std::fs::File::open(path).ok()?;
    let mut buffer = [0u8; MAX_SHEBANG_BYTES];
    let read = file.read(&mut buffer).ok()?;
    let text = String::from_utf8_lossy(&buffer[..read]);
    let line = text.lines().next()?.trim();
    if !line.starts_with("#!") {
        return None;
    }
    Some(cap(line, MAX_SHEBANG_DISPLAY))
}

fn cap(text: &str, max: usize) -> String {
    if text.len() <= max {
        return text.to_string();
    }
    let mut end = max;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_string()
}

fn interpreter_type(line: &str) -> Option<ScriptType> {
    let rest = line.strip_prefix("#!")?.trim();
    let mut parts = rest.split_whitespace();
    let program = parts.next()?;
    let base = program.rsplit('/').next().unwrap_or(program);
    let base = if base == "env" {
        parts.find(|part| !part.starts_with('-'))?
    } else {
        base
    };
    let normalized = base.trim_end_matches(|value: char| value.is_ascii_digit() || value == '.');
    ScriptType::from_interpreter(normalized)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "xfetch-dev-scripts-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn detects_extension_and_shebang() {
        let dir = temp_dir("detect");
        fs::write(dir.join("deploy.sh"), "#!/bin/sh\n").unwrap();
        fs::write(dir.join("setup"), "#!/usr/bin/env -S pwsh -NoProfile\n").unwrap();
        fs::write(dir.join("notes.txt"), "hello").unwrap();

        let sh = detect(&dir, &dir.join("deploy.sh")).expect("shell script");
        assert_eq!(sh.kind, ScriptType::Sh);
        assert_eq!(sh.name, "deploy.sh");
        assert_eq!(sh.path, "deploy.sh");

        let ps = detect(&dir, &dir.join("setup")).expect("powershell script");
        assert_eq!(ps.kind, ScriptType::PowerShell);

        assert!(detect(&dir, &dir.join("notes.txt")).is_none());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn parses_interpreters() {
        assert_eq!(interpreter_type("#!/usr/bin/env bash"), Some(ScriptType::Sh));
        assert_eq!(
            interpreter_type("#!/usr/bin/env -S python3 -u"),
            Some(ScriptType::Python)
        );
        assert_eq!(interpreter_type("#!/bin/sh"), Some(ScriptType::Sh));
        assert_eq!(
            interpreter_type("#!/usr/bin/pwsh"),
            Some(ScriptType::PowerShell)
        );
        assert_eq!(interpreter_type("#!/usr/bin/env ruby"), Some(ScriptType::Ruby));
        assert_eq!(interpreter_type("plain text"), None);
    }
}
