// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

const INSTRUCTIONS: &[&str] = &[
    "FROM",
    "RUN",
    "CMD",
    "LABEL",
    "MAINTAINER",
    "EXPOSE",
    "ENV",
    "ADD",
    "COPY",
    "ENTRYPOINT",
    "VOLUME",
    "USER",
    "WORKDIR",
    "ARG",
    "ONBUILD",
    "STOPSIGNAL",
    "HEALTHCHECK",
    "SHELL",
];

struct Stage {
    name: Option<String>,
}

pub(super) fn validate(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let mut stages: Vec<Stage> = Vec::new();
    let mut current_stage: Option<usize> = None;
    let mut has_from = false;

    for (line_number, (instruction, rest)) in logical_lines(text) {
        let name = instruction.to_ascii_uppercase();
        if !INSTRUCTIONS.contains(&name.as_str()) {
            errors.push(format!(
                "line {line_number}: unknown instruction '{instruction}'"
            ));
            continue;
        }
        if name != "FROM" && name != "ARG" && name != "ONBUILD" && current_stage.is_none() {
            errors.push(format!("line {line_number}: '{name}' appears before FROM"));
        }
        match name.as_str() {
            "FROM" => {
                let tokens: Vec<&str> = rest.split_whitespace().collect();
                let mut image = None;
                let mut index = 0;
                while index < tokens.len() {
                    let token = tokens[index];
                    if token.starts_with("--") {
                        index += 1;
                        continue;
                    }
                    image = Some(token);
                    index += 1;
                    break;
                }
                if image.is_none() {
                    errors.push(format!("line {line_number}: FROM requires an image"));
                }
                let mut stage_name = None;
                if index < tokens.len() {
                    let keyword = tokens[index].to_ascii_uppercase();
                    if keyword == "AS" {
                        match tokens.get(index + 1) {
                            Some(alias) if !alias.starts_with("--") => {
                                let alias = alias.to_ascii_lowercase();
                                if stages
                                    .iter()
                                    .any(|stage| stage.name.as_deref() == Some(alias.as_str()))
                                {
                                    errors.push(format!(
                                        "line {line_number}: duplicate stage name '{alias}'"
                                    ));
                                }
                                stage_name = Some(alias);
                            }
                            _ => {
                                errors.push(format!("line {line_number}: AS requires a stage name"))
                            }
                        }
                    }
                }
                stages.push(Stage { name: stage_name });
                current_stage = Some(stages.len() - 1);
                has_from = true;
            }
            "COPY" | "ADD" => {
                let tokens: Vec<&str> = rest.split_whitespace().collect();
                for token in tokens.iter().filter(|token| token.starts_with("--from=")) {
                    let source = token["--from=".len()..].to_ascii_lowercase();
                    let known = source
                        .parse::<usize>()
                        .is_ok_and(|index| index < stages.len())
                        || stages
                            .iter()
                            .any(|stage| stage.name.as_deref() == Some(source.as_str()));
                    if !known {
                        errors.push(format!(
                            "line {line_number}: COPY --from references unknown stage '{source}'"
                        ));
                    }
                }
            }
            _ => {}
        }
    }
    if !has_from {
        errors.push("Dockerfile has no FROM instruction".to_string());
    }
    errors
}

fn logical_lines(text: &str) -> Vec<(usize, (String, String))> {
    let mut lines = Vec::new();
    let mut buffer = String::new();
    let mut start_line = 1usize;
    for (index, raw) in text.lines().enumerate() {
        let line_number = index + 1;
        let trimmed_start = raw.trim_start();
        if buffer.is_empty() {
            if trimmed_start.is_empty() || trimmed_start.starts_with('#') {
                continue;
            }
            start_line = line_number;
        } else if trimmed_start.starts_with('#') {
            continue;
        }
        let trimmed_end = raw.trim_end();
        if let Some(stripped) = trimmed_end.strip_suffix('\\') {
            if buffer.is_empty() {
                buffer.push_str(stripped);
            } else {
                buffer.push(' ');
                buffer.push_str(trimmed_start);
            }
            continue;
        }
        if buffer.is_empty() {
            buffer.push_str(trimmed_start);
        } else {
            buffer.push(' ');
            buffer.push_str(trimmed_start);
        }
        let logical = buffer.trim().to_string();
        buffer.clear();
        if let Some((instruction, rest)) = logical.split_once(char::is_whitespace) {
            lines.push((
                start_line,
                (instruction.to_string(), rest.trim().to_string()),
            ));
        } else {
            lines.push((start_line, (logical, String::new())));
        }
    }
    if !buffer.trim().is_empty() {
        let logical = buffer.trim().to_string();
        if let Some((instruction, rest)) = logical.split_once(char::is_whitespace) {
            lines.push((
                start_line,
                (instruction.to_string(), rest.trim().to_string()),
            ));
        } else {
            lines.push((start_line, (logical, String::new())));
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_dockerfile() {
        let valid = "FROM rust:1 AS build\nWORKDIR /src\nRUN cargo build\n\nFROM debian:stable\nCOPY --from=build /src/app /app\n";
        assert!(validate(valid).is_empty());
        assert_eq!(validate("RUN echo hi\n").len(), 2);
        assert_eq!(validate("FROM a AS build\nFROM b AS build\n").len(), 1);
        assert_eq!(validate("FROM a\nCOPY --from=missing /a /b\n").len(), 1);
        assert_eq!(validate("FROM a\nBOGUS thing\n").len(), 1);
    }
}
